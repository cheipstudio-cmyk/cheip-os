// Raven Monitor Native — Pure Rust GTK4/Cairo AMOLED Hardware Dashboard
// Live Tensor GS101 thermals, battery mA/V/W, RAM sparkline, quick hardware controls

use std::cell::RefCell;
use std::collections::VecDeque;
use std::f64::consts::PI;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::path::Path;
use std::process::{Command, Stdio};

const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.card {
    background-color: #101218;
    border: none;
    border-radius: 30px;
    padding: 18px;
}
.card-title { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.2px; }
.big-val { font-size: 28px; font-weight: 700; color: #f8f9fb; }
.meta { font-size: 12px; color: #9aa0ad; }
.chip {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #e6e9ef;
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.4px;
    padding: 14px 16px;
    box-shadow: none;
    transition: all 140ms ease;
}
.chip:active {
    background-color: #f4f5f7;
    color: #000000;
}
.chip.active-on {
    background-image: none;
    background-color: #f4f5f7;
    color: #000000;
}
.status { font-size: 11px; font-weight: 600; color: #9aa0ad; letter-spacing: 0.4px; }
"#;

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;
type CairoT = c_void;

const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;
const GTK_POLICY_NEVER: c_int = 2;
const GTK_POLICY_AUTOMATIC: c_int = 1;

#[link(name = "gtk-4")]
extern "C" {
    fn gtk_application_new(id: *const c_char, flags: c_int) -> *mut GApplication;
    fn gtk_application_window_new(app: *mut GApplication) -> *mut GtkWidget;
    fn gtk_window_set_title(w: *mut GtkWidget, title: *const c_char);
    fn gtk_window_set_default_size(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_window_set_decorated(w: *mut GtkWidget, setting: c_int);
    fn gtk_window_maximize(w: *mut GtkWidget);
    fn gtk_window_set_child(w: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_window_present(w: *mut GtkWidget);
    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_append(b: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_box_set_homogeneous(b: *mut GtkWidget, h: c_int);
    fn gtk_scrolled_window_new() -> *mut GtkWidget;
    fn gtk_scrolled_window_set_child(sw: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_scrolled_window_set_policy(sw: *mut GtkWidget, h: c_int, v: c_int);
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_hexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_size_request(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_remove_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_queue_draw(w: *mut GtkWidget);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_drawing_area_new() -> *mut GtkWidget;
    fn gtk_drawing_area_set_draw_func(
        area: *mut GtkWidget,
        func: extern "C" fn(*mut GtkWidget, *mut CairoT, c_int, c_int, *mut c_void),
        data: *mut c_void,
        destroy: *const c_void,
    );
    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_string(p: *mut GtkCssProvider, s: *const c_char);
    fn gdk_display_get_default() -> *mut GdkDisplay;
    fn gtk_style_context_add_provider_for_display(
        d: *mut GdkDisplay,
        p: *mut GtkStyleProvider,
        prio: c_uint,
    );
}

#[link(name = "cairo")]
extern "C" {
    fn cairo_set_source_rgba(cr: *mut CairoT, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_set_line_width(cr: *mut CairoT, w: c_double);
    fn cairo_set_line_cap(cr: *mut CairoT, cap: c_int);
    fn cairo_arc(cr: *mut CairoT, xc: c_double, yc: c_double, r: c_double, a1: c_double, a2: c_double);
    fn cairo_stroke(cr: *mut CairoT);
    fn cairo_move_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_line_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_close_path(cr: *mut CairoT);
    fn cairo_fill(cr: *mut CairoT);
}

#[link(name = "gio-2.0")]
extern "C" {
    fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int;
}

#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(
        inst: *mut GObject,
        sig: *const c_char,
        cb: *const c_void,
        data: *mut c_void,
        destroy: *const c_void,
        flags: c_int,
    ) -> c_ulong;
    fn g_object_unref(o: *mut c_void);
}

#[link(name = "glib-2.0")]
extern "C" {
    fn g_timeout_add(interval: c_uint, cb: extern "C" fn(*mut c_void) -> c_int, data: *mut c_void) -> c_uint;
}

fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}

fn read_trim(p: &str) -> String {
    fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn read_i64(p: &str) -> i64 {
    read_trim(p).parse().unwrap_or(0)
}

#[derive(Clone, Default)]
struct Metrics {
    bat_pct: f64,
    bat_status: String,
    bat_mv: f64,
    bat_ma: f64,
    ram_used_mb: f64,
    ram_total_mb: f64,
    temp_x1: f64,
    temp_big: f64,
    temp_mid: f64,
    temp_gpu: f64,
    temp_bat: f64,
    brightness: i64,
    caffeine: bool,
}

fn sample_metrics() -> Metrics {
    let mut m = Metrics::default();
    m.bat_pct = read_i64("/sys/class/power_supply/max170xx_battery/capacity") as f64;
    m.bat_status = read_trim("/sys/class/power_supply/max170xx_battery/status");
    m.bat_mv = read_i64("/sys/class/power_supply/max170xx_battery/voltage_now") as f64 / 1000.0;
    m.bat_ma = read_i64("/sys/class/power_supply/max170xx_battery/current_now") as f64 / 1000.0;

    if let Ok(mem) = fs::read_to_string("/proc/meminfo") {
        let mut total = 0.0;
        let mut avail = 0.0;
        for line in mem.lines() {
            if line.starts_with("MemTotal:") {
                total = line.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
            } else if line.starts_with("MemAvailable:") {
                avail = line.split_whitespace().nth(1).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
            }
        }
        m.ram_total_mb = total;
        m.ram_used_mb = (total - avail).max(0.0);
    }

    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let p = e.path();
            let t = fs::read_to_string(p.join("type")).unwrap_or_default().trim().to_string();
            let val = fs::read_to_string(p.join("temp")).unwrap_or_default().trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
            match t.as_str() {
                "cpu-x1-thermal" => m.temp_x1 = val,
                "cpu-big-thermal" => m.temp_big = val,
                "cpu-mid-thermal" => m.temp_mid = val,
                "gpu-thermal" => m.temp_gpu = val,
                "max170xx_battery" => m.temp_bat = val,
                _ => {}
            }
        }
    }

    m.brightness = read_i64("/sys/class/backlight/1c2c0000.dsi.0/brightness");
    m.caffeine = Path::new("/run/caffeine.pid").exists();
    m
}

struct State {
    m: Metrics,
    ram_hist: VecDeque<f64>,
    temp_hist: VecDeque<f64>,
    phase: f64,
    gauge_area: *mut GtkWidget,
    graph_area: *mut GtkWidget,
    bat_lbl: *mut GtkWidget,
    temp_lbl: *mut GtkWidget,
    ram_lbl: *mut GtkWidget,
    status_lbl: *mut GtkWidget,
    caffeine_btn: *mut GtkWidget,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

extern "C" fn draw_gauges(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let w = width as f64;
        let h = height as f64;
        let r = (h * 0.36).min(w / 7.2);
        let cy = h * 0.48;
        let ram_frac = if st.m.ram_total_mb > 0.0 { st.m.ram_used_mb / st.m.ram_total_mb } else { 0.0 };
        let items = [
            (w * 0.17, st.m.bat_pct / 100.0, (0.95, 0.96, 0.98)),
            (w * 0.50, (st.m.temp_x1 / 100.0).clamp(0.0, 1.0), (1.0, 0.30, 0.24)),
            (w * 0.83, ram_frac.clamp(0.0, 1.0), (0.78, 0.84, 1.0)),
        ];
        unsafe {
            cairo_set_line_cap(cr, 1); // ROUND
            for (cx, frac, (cr_r, cr_g, cr_b)) in items {
                let start = 0.75 * PI;
                let sweep = 1.50 * PI;
                // Track
                cairo_set_line_width(cr, 9.0);
                cairo_set_source_rgba(cr, 0.14, 0.16, 0.22, 1.0);
                cairo_arc(cr, cx, cy, r, start, start + sweep);
                cairo_stroke(cr);
                // Glow
                let pulse = 0.22 + 0.08 * st.phase.sin();
                cairo_set_line_width(cr, 15.0);
                cairo_set_source_rgba(cr, cr_r, cr_g, cr_b, pulse);
                cairo_arc(cr, cx, cy, r, start, start + sweep * frac.max(0.02));
                cairo_stroke(cr);
                // Active arc
                cairo_set_line_width(cr, 9.0);
                cairo_set_source_rgba(cr, cr_r, cr_g, cr_b, 1.0);
                cairo_arc(cr, cx, cy, r, start, start + sweep * frac.max(0.02));
                cairo_stroke(cr);
            }
        }
    });
}

extern "C" fn draw_sparklines(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let w = width as f64;
        let h = height as f64;
        unsafe {
            // Subtle horizontal grid
            cairo_set_line_width(cr, 1.0);
            cairo_set_source_rgba(cr, 0.16, 0.19, 0.25, 0.6);
            for frac in [0.25, 0.5, 0.75] {
                cairo_move_to(cr, 0.0, h * frac);
                cairo_line_to(cr, w, h * frac);
                cairo_stroke(cr);
            }
            // Temperature sparkline (orange)
            let draw_line = |hist: &VecDeque<f64>, maxv: f64, r: f64, g: f64, bl: f64| {
                if hist.len() < 2 { return; }
                let step = w / ((hist.len() - 1) as f64).max(1.0);
                cairo_set_line_width(cr, 2.5);
                cairo_set_source_rgba(cr, r, g, bl, 0.95);
                for (i, v) in hist.iter().enumerate() {
                    let x = i as f64 * step;
                    let y = h - ((v / maxv).clamp(0.05, 0.98) * h);
                    if i == 0 { cairo_move_to(cr, x, y); } else { cairo_line_to(cr, x, y); }
                }
                cairo_stroke(cr);
                // Area fill
                cairo_set_source_rgba(cr, r, g, bl, 0.12);
                for (i, v) in hist.iter().enumerate() {
                    let x = i as f64 * step;
                    let y = h - ((v / maxv).clamp(0.05, 0.98) * h);
                    if i == 0 { cairo_move_to(cr, x, h); cairo_line_to(cr, x, y); } else { cairo_line_to(cr, x, y); }
                }
                cairo_line_to(cr, w, h);
                cairo_close_path(cr);
                cairo_fill(cr);
            };
            draw_line(&st.temp_hist, 95.0, 1.0, 0.55, 0.25);
            draw_line(&st.ram_hist, st.m.ram_total_mb.max(1.0), 0.45, 0.68, 1.0);
        }
    });
}

fn update_labels() {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let watts = (st.m.bat_mv * st.m.bat_ma) / 1_000_000.0;
        let bat_s = format!(
            "{:.0}% · {} · {:.2} V · {:+.0} mA ({:+.2} W)",
            st.m.bat_pct, st.m.bat_status, st.m.bat_mv / 1000.0, st.m.bat_ma, watts
        );
        let temp_s = format!(
            "X1 {:.0}°C · Big {:.0}°C · Mid {:.0}°C · GPU {:.0}°C · Bat {:.0}°C",
            st.m.temp_x1, st.m.temp_big, st.m.temp_mid, st.m.temp_gpu, st.m.temp_bat
        );
        let ram_s = format!(
            "RAM {:.0} / {:.0} MB · Luminosità {}/4095",
            st.m.ram_used_mb, st.m.ram_total_mb, st.m.brightness
        );
        unsafe {
            gtk_label_set_text(st.bat_lbl, cstr(&bat_s).as_ptr());
            gtk_label_set_text(st.temp_lbl, cstr(&temp_s).as_ptr());
            gtk_label_set_text(st.ram_lbl, cstr(&ram_s).as_ptr());
            let cls = cstr("active-on");
            if st.m.caffeine {
                gtk_widget_add_css_class(st.caffeine_btn, cls.as_ptr());
                gtk_label_set_text(st.status_lbl, cstr("☕ Caffeine attivo").as_ptr());
            } else {
                gtk_widget_remove_css_class(st.caffeine_btn, cls.as_ptr());
            }
        }
    });
}

fn set_status(msg: &str) {
    ST.with(|s| {
        if let Some(st) = s.borrow().as_ref() {
            unsafe { gtk_label_set_text(st.status_lbl, cstr(msg).as_ptr()); }
        }
    });
}

extern "C" fn on_action(_btn: *mut GtkWidget, data: *mut c_void) {
    match data as usize {
        0 => {
            if Path::new("/run/caffeine.pid").exists() {
                let _ = fs::remove_file("/run/caffeine.pid");
                set_status("Caffeine disattivato");
            } else {
                let _ = fs::write("/run/caffeine.pid", "1");
                set_status("Caffeine attivato");
            }
        }
        1 => {
            let _ = Command::new("/usr/local/bin/raven-ai-stop").stdout(Stdio::null()).stderr(Stdio::null()).spawn();
            set_status("Modelli AI arrestati — RAM liberata!");
        }
        2 => {
            let _ = Command::new("sh").args(["-c", "printf 'linux.desktop.raven-monitor|Raven Monitor|Notifica test con chime!\\n' > /run/cheip-notify.fifo; aplay -q -D plughw:0,5 /tmp/notif_chime.wav 2>/dev/null || true"]).spawn();
            set_status("Notifica + chime stereo inviati!");
        }
        3 => {
            let _ = fs::write("/sys/class/backlight/1c2c0000.dsi.0/brightness", "12");
            set_status("Luminosità minima OLED (12/4095)");
        }
        4 => {
            let _ = fs::write("/sys/class/backlight/1c2c0000.dsi.0/brightness", "2600");
            set_status("Luminosità alta (2600/4095)");
        }
        _ => {}
    }
}

extern "C" fn tick_sample(_d: *mut c_void) -> c_int {
    let m = sample_metrics();
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.ram_hist.push_back(m.ram_used_mb);
            if st.ram_hist.len() > 40 { st.ram_hist.pop_front(); }
            st.temp_hist.push_back(m.temp_x1);
            if st.temp_hist.len() > 40 { st.temp_hist.pop_front(); }
            st.m = m;
            unsafe { gtk_widget_queue_draw(st.graph_area); }
        }
    });
    update_labels();
    1
}

extern "C" fn tick_anim(_d: *mut c_void) -> c_int {
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.phase += 0.14;
            unsafe { gtk_widget_queue_draw(st.gauge_area); }
        }
    });
    1
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() {
            gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Raven Monitor").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let sw = gtk_scrolled_window_new();
        gtk_scrolled_window_set_policy(sw, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
        gtk_widget_set_margin_top(root, 18);
        gtk_widget_set_margin_bottom(root, 20);
        gtk_widget_set_margin_start(root, 14);
        gtk_widget_set_margin_end(root, 14);

        let t = gtk_label_new(cstr("Monitor").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr());
        gtk_label_set_xalign(t, 0.0);
        let sub = gtk_label_new(cstr("●  TENSOR GS101  ·  LIVE").as_ptr());
        gtk_widget_add_css_class(sub, cstr("sub").as_ptr());
        gtk_label_set_xalign(sub, 0.0);
        gtk_box_append(root, t);
        gtk_box_append(root, sub);

        // Animated gauges card
        let gcard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
        gtk_widget_add_css_class(gcard, cstr("card").as_ptr());
        let gtitle = gtk_label_new(cstr("BATTERIA   ·   CPU X1   ·   RAM").as_ptr());
        gtk_widget_add_css_class(gtitle, cstr("card-title").as_ptr());
        gtk_box_append(gcard, gtitle);
        let gauge_area = gtk_drawing_area_new();
        gtk_widget_set_size_request(gauge_area, -1, 130);
        gtk_drawing_area_set_draw_func(gauge_area, draw_gauges, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(gcard, gauge_area);
        let bat_lbl = gtk_label_new(cstr("").as_ptr());
        gtk_widget_add_css_class(bat_lbl, cstr("meta").as_ptr());
        gtk_box_append(gcard, bat_lbl);
        gtk_box_append(root, gcard);

        // Sparkline card
        let scard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
        gtk_widget_add_css_class(scard, cstr("card").as_ptr());
        let stitle = gtk_label_new(cstr("STORICO LIVE (TEMP ARANCIONE · RAM BLU)").as_ptr());
        gtk_widget_add_css_class(stitle, cstr("card-title").as_ptr());
        gtk_label_set_xalign(stitle, 0.0);
        gtk_box_append(scard, stitle);
        let graph_area = gtk_drawing_area_new();
        gtk_widget_set_size_request(graph_area, -1, 120);
        gtk_drawing_area_set_draw_func(graph_area, draw_sparklines, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(scard, graph_area);
        let temp_lbl = gtk_label_new(cstr("").as_ptr());
        gtk_widget_add_css_class(temp_lbl, cstr("meta").as_ptr());
        gtk_label_set_xalign(temp_lbl, 0.0);
        gtk_box_append(scard, temp_lbl);
        let ram_lbl = gtk_label_new(cstr("").as_ptr());
        gtk_widget_add_css_class(ram_lbl, cstr("meta").as_ptr());
        gtk_label_set_xalign(ram_lbl, 0.0);
        gtk_box_append(scard, ram_lbl);
        gtk_box_append(root, scard);

        // Quick controls card
        let ccard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
        gtk_widget_add_css_class(ccard, cstr("card").as_ptr());
        let ctitle = gtk_label_new(cstr("CONTROLLI RAPIDI").as_ptr());
        gtk_widget_add_css_class(ctitle, cstr("card-title").as_ptr());
        gtk_label_set_xalign(ctitle, 0.0);
        gtk_box_append(ccard, ctitle);

        let r1 = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_box_set_homogeneous(r1, 1);
        let caf_btn = gtk_button_new_with_label(cstr("☕ Caffeine").as_ptr());
        gtk_widget_add_css_class(caf_btn, cstr("chip").as_ptr());
        g_signal_connect_data(caf_btn, cstr("clicked").as_ptr(), on_action as *const c_void, 0 as *mut c_void, std::ptr::null(), 0);
        let ai_btn = gtk_button_new_with_label(cstr("🧹 Stop AI").as_ptr());
        gtk_widget_add_css_class(ai_btn, cstr("chip").as_ptr());
        g_signal_connect_data(ai_btn, cstr("clicked").as_ptr(), on_action as *const c_void, 1 as *mut c_void, std::ptr::null(), 0);
        gtk_box_append(r1, caf_btn);
        gtk_box_append(r1, ai_btn);
        gtk_box_append(ccard, r1);

        let r2 = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_box_set_homogeneous(r2, 1);
        let n_btn = gtk_button_new_with_label(cstr("🔔 Test Notifica").as_ptr());
        gtk_widget_add_css_class(n_btn, cstr("chip").as_ptr());
        g_signal_connect_data(n_btn, cstr("clicked").as_ptr(), on_action as *const c_void, 2 as *mut c_void, std::ptr::null(), 0);
        let bl_lo = gtk_button_new_with_label(cstr("🌙 Min OLED").as_ptr());
        gtk_widget_add_css_class(bl_lo, cstr("chip").as_ptr());
        g_signal_connect_data(bl_lo, cstr("clicked").as_ptr(), on_action as *const c_void, 3 as *mut c_void, std::ptr::null(), 0);
        gtk_box_append(r2, n_btn);
        gtk_box_append(r2, bl_lo);
        gtk_box_append(ccard, r2);

        let bl_hi = gtk_button_new_with_label(cstr("☀ Luminosità Alta").as_ptr());
        gtk_widget_add_css_class(bl_hi, cstr("chip").as_ptr());
        g_signal_connect_data(bl_hi, cstr("clicked").as_ptr(), on_action as *const c_void, 4 as *mut c_void, std::ptr::null(), 0);
        gtk_box_append(ccard, bl_hi);

        let status_lbl = gtk_label_new(cstr("Live · aggiornamento 1s").as_ptr());
        gtk_widget_add_css_class(status_lbl, cstr("status").as_ptr());
        gtk_label_set_xalign(status_lbl, 0.0);
        gtk_box_append(ccard, status_lbl);
        gtk_box_append(root, ccard);

        gtk_scrolled_window_set_child(sw, root);
        gtk_widget_set_vexpand(sw, 1);
        gtk_widget_set_hexpand(sw, 1);
        gtk_window_set_child(win, sw);

        let m = sample_metrics();
        let mut rh = VecDeque::new();
        let mut th = VecDeque::new();
        for _ in 0..20 {
            rh.push_back(m.ram_used_mb);
            th.push_back(m.temp_x1);
        }
        ST.with(|s| {
            *s.borrow_mut() = Some(State {
                m, ram_hist: rh, temp_hist: th, phase: 0.0,
                gauge_area, graph_area, bat_lbl, temp_lbl, ram_lbl, status_lbl,
                caffeine_btn: caf_btn,
            });
        });
        update_labels();
        g_timeout_add(1000, tick_sample, std::ptr::null_mut());
        g_timeout_add(50, tick_anim, std::ptr::null_mut());
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.monitor").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
