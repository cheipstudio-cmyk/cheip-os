// SPDX-License-Identifier: GPL-2.0-only
/*
 * Samsung S6E3HC3-C10 MIPI DSI command-mode AMOLED panel driver
 * for Google Pixel 6 Pro (raven / GS101).
 *
 * Keeps the bootloader-trained DSIM/D-PHY/TE link intact so DECON0 can
 * hand over cleanly from simpledrm without disturbing the panel or the
 * shared s6sy791 touch flex.
 */

#include <linux/backlight.h>
#include <linux/delay.h>
#include <linux/module.h>
#include <linux/of.h>

#include <drm/drm_connector.h>
#include <drm/drm_modes.h>
#include <drm/drm_mipi_dsi.h>
#include <drm/drm_panel.h>

#define S6E3HC3_BRIGHTNESS_MIN		4
#define S6E3HC3_BRIGHTNESS_DEFAULT	1024
#define S6E3HC3_BRIGHTNESS_MAX		4095

struct s6e3hc3 {
	struct drm_panel panel;
	struct mipi_dsi_device *dsi;
	struct drm_connector *connector;
	int cur_level;
};

static inline struct s6e3hc3 *to_s6e3hc3(struct drm_panel *panel)
{
	return container_of(panel, struct s6e3hc3, panel);
}

/* Official Google panel-samsung-s6e3hc3-c10 timings for Pixel 6 Pro (raven) */
static const struct drm_display_mode s6e3hc3_mode_60 = {
	.name = "1440x3120x60",
	.clock = 298620,
	.hdisplay = 1440,
	.hsync_start = 1440 + 80,
	.hsync_end = 1440 + 80 + 24,
	.htotal = 1440 + 80 + 24 + 36,
	.vdisplay = 3120,
	.vsync_start = 3120 + 12,
	.vsync_end = 3120 + 12 + 4,
	.vtotal = 3120 + 12 + 4 + 14,
	.width_mm = 71,
	.height_mm = 154,
};

static const struct drm_display_mode s6e3hc3_mode_120 = {
	.name = "1440x3120x120",
	.clock = 597240,
	.hdisplay = 1440,
	.hsync_start = 1440 + 80,
	.hsync_end = 1440 + 80 + 24,
	.htotal = 1440 + 80 + 24 + 36,
	.vdisplay = 3120,
	.vsync_start = 3120 + 12,
	.vsync_end = 3120 + 12 + 4,
	.vtotal = 3120 + 12 + 4 + 14,
	.width_mm = 71,
	.height_mm = 154,
};

static int s6e3hc3_bl_update_status(struct backlight_device *bl)
{
	struct s6e3hc3 *ctx = bl_get_data(bl);
	int target = backlight_get_brightness(bl);
	int start = ctx->cur_level;
	int ret = 0;

	if (!ctx->panel.prepared)
		return 0;

	if (target && target < S6E3HC3_BRIGHTNESS_MIN)
		target = S6E3HC3_BRIGHTNESS_MIN;

	/* Smooth perceptual fade on screen off/on (or large brightness jumps) */
	if (target != start && (target == 0 || start == 0 || abs(target - start) > 600)) {
		const int steps = 16;
		const int delay_ms = (target == 0) ? 14 : 11; /* ~224ms off / ~176ms on */
		int i;

		for (i = 1; i <= steps; i++) {
			/* Quadratic ease-in-out for natural OLED brightness curve */
			int num = (target < start) ? (steps - i) : i;
			int curved = (target < start)
				? (start * num * num) / (steps * steps)
				: start + ((target - start) * i * i) / (steps * steps);

			if (curved && curved < S6E3HC3_BRIGHTNESS_MIN)
				curved = S6E3HC3_BRIGHTNESS_MIN;
			if (i == steps)
				curved = target;

			ret = mipi_dsi_dcs_set_display_brightness_large(ctx->dsi, curved);
			if (ret < 0)
				break;
			if (i < steps)
				msleep(delay_ms);
		}
	} else {
		ret = mipi_dsi_dcs_set_display_brightness_large(ctx->dsi, target);
	}

	if (ret == 0)
		ctx->cur_level = target;
	return ret;
}

static const struct backlight_ops s6e3hc3_bl_ops = {
	.update_status = s6e3hc3_bl_update_status,
};

static int s6e3hc3_prepare(struct drm_panel *panel)
{
	/* Bootloader leaves S6E3HC3 awake, configured, and sending TE. */
	return 0;
}

static int s6e3hc3_enable(struct drm_panel *panel)
{
	return 0;
}

static int s6e3hc3_disable(struct drm_panel *panel)
{
	return 0;
}

static int s6e3hc3_unprepare(struct drm_panel *panel)
{
	return 0;
}

static int s6e3hc3_get_modes(struct drm_panel *panel,
			     struct drm_connector *connector)
{
	struct s6e3hc3 *ctx = to_s6e3hc3(panel);
	struct drm_display_mode *mode;

	ctx->connector = connector;

	mode = drm_mode_duplicate(connector->dev, &s6e3hc3_mode_120);
	if (!mode)
		return -ENOMEM;
	drm_mode_set_name(mode);
	mode->type = DRM_MODE_TYPE_DRIVER | DRM_MODE_TYPE_PREFERRED;
	drm_mode_probed_add(connector, mode);

	mode = drm_mode_duplicate(connector->dev, &s6e3hc3_mode_60);
	if (!mode)
		return -ENOMEM;
	drm_mode_set_name(mode);
	mode->type = DRM_MODE_TYPE_DRIVER;
	drm_mode_probed_add(connector, mode);

	connector->display_info.width_mm = mode->width_mm;
	connector->display_info.height_mm = mode->height_mm;

	return 2;
}

static const struct drm_panel_funcs s6e3hc3_panel_funcs = {
	.prepare = s6e3hc3_prepare,
	.enable = s6e3hc3_enable,
	.disable = s6e3hc3_disable,
	.unprepare = s6e3hc3_unprepare,
	.get_modes = s6e3hc3_get_modes,
};

static int s6e3hc3_probe(struct mipi_dsi_device *dsi)
{
	const struct backlight_properties bl_props = {
		.type = BACKLIGHT_RAW,
		.brightness = S6E3HC3_BRIGHTNESS_DEFAULT,
		.max_brightness = S6E3HC3_BRIGHTNESS_MAX,
	};
	struct device *dev = &dsi->dev;
	struct s6e3hc3 *ctx;
	int ret;

	ctx = devm_drm_panel_alloc(dev, struct s6e3hc3, panel,
				   &s6e3hc3_panel_funcs,
				   DRM_MODE_CONNECTOR_DSI);
	if (IS_ERR(ctx))
		return PTR_ERR(ctx);

	ctx->dsi = dsi;
	ctx->cur_level = S6E3HC3_BRIGHTNESS_DEFAULT;
	mipi_dsi_set_drvdata(dsi, ctx);

	dsi->lanes = 4;
	dsi->format = MIPI_DSI_FMT_RGB888;
	dsi->mode_flags = MIPI_DSI_CLOCK_NON_CONTINUOUS;

	ctx->panel.backlight = devm_backlight_device_register(dev, dev_name(dev),
							      dev, ctx,
							      &s6e3hc3_bl_ops,
							      &bl_props);
	if (IS_ERR(ctx->panel.backlight))
		return dev_err_probe(dev, PTR_ERR(ctx->panel.backlight),
				     "failed to register backlight\n");

	drm_panel_add(&ctx->panel);

	ret = mipi_dsi_attach(dsi);
	if (ret < 0) {
		drm_panel_remove(&ctx->panel);
		return dev_err_probe(dev, ret, "failed to attach to DSI host\n");
	}

	dev_info(dev, "Samsung S6E3HC3-C10 (1440x3120 60/120Hz) attached\n");
	return 0;
}

static void s6e3hc3_remove(struct mipi_dsi_device *dsi)
{
	struct s6e3hc3 *ctx = mipi_dsi_get_drvdata(dsi);

	mipi_dsi_detach(dsi);
	drm_panel_remove(&ctx->panel);
}

static const struct of_device_id s6e3hc3_of_match[] = {
	{ .compatible = "samsung,s6e3hc3" },
	{ .compatible = "samsung,s6e3fc3" },
	{ }
};
MODULE_DEVICE_TABLE(of, s6e3hc3_of_match);

static struct mipi_dsi_driver s6e3hc3_driver = {
	.probe = s6e3hc3_probe,
	.remove = s6e3hc3_remove,
	.driver = {
		.name = "panel-samsung-s6e3hc3",
		.of_match_table = s6e3hc3_of_match,
	},
};
module_mipi_dsi_driver(s6e3hc3_driver);

MODULE_DESCRIPTION("Samsung S6E3HC3-C10 DSI panel driver for Pixel 6 Pro (raven)");
MODULE_LICENSE("GPL");
