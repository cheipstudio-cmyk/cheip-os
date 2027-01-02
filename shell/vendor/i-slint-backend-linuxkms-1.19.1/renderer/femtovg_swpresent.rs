// Cheip OS (Lenovo TB-X505F and other render-only GPUs): FemtoVG on the GPU,
// the frame copied back to the framebuffer the panel already scans out.
//
// The TB-X505F's panel stays on simpledrm (the framebuffer lk2nd hands over):
// msm binds the GPU alone with `separate_gpu_kms=1`, so the Adreno 505 has a
// render node (/dev/dri/renderD128) and a card node with no connector. The
// other GPU renderers present through the DRM device they draw on, and the
// Lumia's femtovg-mdp writes the MDP registers of an msm8226 — neither works
// here. This one draws with GLES into a linear gbm buffer on the render node,
// then copies the pixels with the CPU into the display's dumb buffer
// (swdisplay, the same display the software renderer uses).
//
// The drawing (tessellation and rasterisation) runs on the Adreno; only the
// copy of one frame (800x1280x4 bytes) is CPU work. On any problem at start
// it falls back to the software renderer, like femtovg_mdp does.

use std::{num::NonZeroU32, rc::Rc};

use gbm::AsRaw;
use i_slint_core::platform::PlatformError;
use i_slint_core::renderer::DrawOutcome;
use i_slint_renderer_femtovg::FemtoVGRendererExt;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use glutin::{
    context::{ContextApi, ContextAttributesBuilder},
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface},
};

use crate::display::{Presenter, RenderingRotation};

/// The framebuffer formats the copy can write into. Xrgb8888 first: it is
/// what simpledrm and the DRM drivers negotiate.
const SWPRESENT_FORMATS: &[drm::buffer::DrmFourcc] = &[
    drm::buffer::DrmFourcc::Xrgb8888,
    drm::buffer::DrmFourcc::Argb8888,
    drm::buffer::DrmFourcc::Bgra8888,
];

pub struct FemtoVGSwPresentRendererAdapter {
    renderer:
        i_slint_renderer_femtovg::FemtoVGRenderer<i_slint_renderer_femtovg::opengl::OpenGLBackend>,
    /// The gbm device and surface the GPU renders into. The renderer's EGL
    /// context holds its own Rc; this one locks the front buffer to read it.
    target: Rc<GbmTarget>,
    display: std::sync::Arc<dyn crate::display::swdisplay::SoftwareBufferDisplay>,
    presenter: std::sync::Arc<dyn Presenter>,
    size: i_slint_core::api::PhysicalSize,
}

/// A gbm device on the render node and a linear Xrgb8888 surface on it. Its
/// handles let glutin create the EGL display and window surface from them
/// (the same way MdpDisplay does for the Lumia's MDP pipe).
struct GbmTarget {
    // Declared before gbm_device: the surface must go first
    gbm_surface: gbm::Surface<u64>,
    gbm_device: gbm::Device<std::fs::File>,
}

impl GbmTarget {
    fn new(width: u32, height: u32) -> Result<Self, PlatformError> {
        let node = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/dri/renderD128")
            .map_err(|e| format!("swpresent: no GPU render node: {e}"))?;
        let gbm_device =
            gbm::Device::new(node).map_err(|e| format!("swpresent: gbm device: {e}"))?;
        // Linear: the presenter reads the pixels with the CPU, row by row
        let gbm_surface = gbm_device
            .create_surface_with_modifiers2::<u64>(
                width,
                height,
                gbm::Format::Xrgb8888,
                std::iter::once(gbm::Modifier::Linear),
                gbm::BufferObjectFlags::RENDERING,
            )
            .or_else(|_| {
                gbm_device.create_surface::<u64>(
                    width,
                    height,
                    gbm::Format::Xrgb8888,
                    gbm::BufferObjectFlags::RENDERING | gbm::BufferObjectFlags::LINEAR,
                )
            })
            .map_err(|e| format!("swpresent: gbm surface: {e}"))?;
        Ok(Self { gbm_surface, gbm_device })
    }

    fn config_template_builder(&self) -> glutin::config::ConfigTemplateBuilder {
        glutin::config::ConfigTemplateBuilder::new().with_transparency(false).with_alpha_size(0)
    }

    fn filter_gl_config(&self, config: &glutin::config::Config) -> bool {
        match config {
            glutin::config::Config::Egl(egl_config) => {
                drm::buffer::DrmFourcc::try_from(egl_config.native_visual())
                    == Ok(drm::buffer::DrmFourcc::Xrgb8888)
            }
            _ => false,
        }
    }
}

impl HasWindowHandle for GbmTarget {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe {
            let h = raw_window_handle::GbmWindowHandle::new(
                std::ptr::NonNull::from(&*self.gbm_surface.as_raw()).cast(),
            );
            raw_window_handle::WindowHandle::borrow_raw(raw_window_handle::RawWindowHandle::Gbm(h))
        })
    }
}

impl HasDisplayHandle for GbmTarget {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe {
            let h = raw_window_handle::GbmDisplayHandle::new(
                std::ptr::NonNull::from(&*self.gbm_device.as_raw()).cast(),
            );
            raw_window_handle::DisplayHandle::borrow_raw(raw_window_handle::RawDisplayHandle::Gbm(
                h,
            ))
        })
    }
}

struct GlContextWrapper {
    glutin_context: glutin::context::PossiblyCurrentContext,
    glutin_surface: glutin::surface::Surface<glutin::surface::WindowSurface>,
}

impl GlContextWrapper {
    fn new(target: &Rc<GbmTarget>, width: u32, height: u32) -> Result<Self, PlatformError> {
        let width: NonZeroU32 = width.try_into().map_err(|_| {
            format!("swpresent: Attempting to create window surface with an invalid width: {width}")
        })?;
        let height: NonZeroU32 = height.try_into().map_err(|_| {
            format!("swpresent: Attempting to create window surface with an invalid height: {height}")
        })?;

        let display_handle = target.display_handle().unwrap();
        let window_handle = target.window_handle().unwrap();

        let gl_display = unsafe {
            glutin::display::Display::new(
                display_handle.as_raw(),
                glutin::display::DisplayApiPreference::Egl,
            )
            .map_err(|e| format!("swpresent: Error creating EGL display: {e}"))?
        };

        let config_template = target.config_template_builder().build();

        let config = unsafe {
            gl_display
                .find_configs(config_template)
                .map_err(|e| format!("swpresent: Error locating EGL configs: {e}"))?
                .filter(|config| target.filter_gl_config(config))
                .reduce(|accum, config| {
                    let transparency_check = config.supports_transparency().unwrap_or(false)
                        & !accum.supports_transparency().unwrap_or(false);

                    if transparency_check || config.num_samples() < accum.num_samples() {
                        config
                    } else {
                        accum
                    }
                })
                .ok_or("swpresent: Unable to find suitable GL config")?
        };

        let gles_context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(Some(glutin::context::Version {
                major: 2,
                minor: 0,
            })))
            .build(Some(window_handle.as_raw()));

        let fallback_context_attributes =
            ContextAttributesBuilder::new().build(Some(window_handle.as_raw()));

        let not_current_gl_context = unsafe {
            gl_display
                .create_context(&config, &gles_context_attributes)
                .or_else(|_| gl_display.create_context(&config, &fallback_context_attributes))
                .map_err(|e| format!("swpresent: Error creating EGL context: {e}"))?
        };

        let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            window_handle.as_raw(),
            width,
            height,
        );

        let surface = unsafe {
            config
                .display()
                .create_window_surface(&config, &attrs)
                .map_err(|e| format!("swpresent: Error creating EGL window surface: {e}"))?
        };

        let context = not_current_gl_context.make_current(&surface).map_err(
            |glutin_error: glutin::error::Error| -> PlatformError {
                format!("swpresent: Failed to make newly created OpenGL context current: {glutin_error}")
                    .into()
            },
        )?;

        Ok(Self { glutin_context: context, glutin_surface: surface })
    }
}

unsafe impl i_slint_renderer_femtovg::opengl::OpenGLInterface for GlContextWrapper {
    fn ensure_current(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if !self.glutin_context.is_current() {
            self.glutin_context.make_current(&self.glutin_surface).map_err(
                |glutin_error| -> PlatformError {
                    format!("swpresent: Error making context current: {glutin_error}").into()
                },
            )?;
        }
        Ok(())
    }

    fn swap_buffers(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // The presenter reads the frame from the buffer's memory right after
        // this call: wait for the GPU to finish writing it before the swap
        let d = self.glutin_context.display();
        let mut finish = d.get_proc_address(c"glFinish") as usize;
        if finish == 0 {
            finish = gles_sym(c"glFinish");
        }
        if finish != 0 {
            let finish: extern "C" fn() = unsafe { std::mem::transmute(finish) };
            unsafe { finish() };
        }
        self.glutin_surface.swap_buffers(&self.glutin_context).map_err(
            |glutin_error| -> PlatformError {
                format!("FemtoVG swpresent: Error swapping buffers: {glutin_error}").into()
            },
        )?;
        Ok(())
    }

    fn resize(
        &self,
        _width: NonZeroU32,
        _height: NonZeroU32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Ignore resize requests
        Ok(())
    }

    fn get_proc_address(&self, name: &std::ffi::CStr) -> *const std::ffi::c_void {
        self.glutin_context.display().get_proc_address(name)
    }
}

/// GL entry points from libGLESv2, looked up once (the context is current on
/// this thread from the first frame on; before that Mesa's no-op stubs answer)
fn gles_sym(name: &std::ffi::CStr) -> usize {
    use std::sync::OnceLock;
    static LIB: OnceLock<usize> = OnceLock::new();
    let lib = *LIB.get_or_init(|| unsafe {
        nix::libc::dlopen(c"libGLESv2.so.2".as_ptr(), nix::libc::RTLD_NOW | nix::libc::RTLD_GLOBAL)
            as usize
    });
    if lib == 0 {
        return 0;
    }
    unsafe { nix::libc::dlsym(lib as *mut _, name.as_ptr()) as usize }
}

struct ClearFns {
    disable: usize,
    mask_c: usize,
    mask_d: usize,
    mask_s: usize,
    cc: usize,
    cd: usize,
    cs: usize,
    clear: usize,
    bind: usize,
}

/// Whole-target clear of colour, depth and stencil before Slint draws.
/// femtovg only clears with the scissor on and never touches depth, so on
/// Adreno (a tiler) every frame began by reloading the old frame into tile
/// memory (see femtovg_mdp.rs)
fn gl_full_clear() {
    thread_local! { static F: std::cell::Cell<Option<&'static ClearFns>> = const { std::cell::Cell::new(None) }; }
    let f = F.with(|c| {
        if c.get().is_none() {
            let v = ClearFns {
                disable: gles_sym(c"glDisable"),
                mask_c: gles_sym(c"glColorMask"),
                mask_d: gles_sym(c"glDepthMask"),
                mask_s: gles_sym(c"glStencilMask"),
                cc: gles_sym(c"glClearColor"),
                cd: gles_sym(c"glClearDepthf"),
                cs: gles_sym(c"glClearStencil"),
                clear: gles_sym(c"glClear"),
                bind: gles_sym(c"glBindFramebuffer"),
            };
            c.set(Some(Box::leak(Box::new(v))));
        }
        c.get().unwrap()
    });
    if f.clear == 0 || f.disable == 0 || f.bind == 0 {
        return;
    }
    unsafe {
        let disable: extern "C" fn(u32) = std::mem::transmute(f.disable);
        let bind: extern "C" fn(u32, u32) = std::mem::transmute(f.bind);
        let clear: extern "C" fn(u32) = std::mem::transmute(f.clear);
        bind(0x8D40, 0); // GL_FRAMEBUFFER, the window surface
        disable(0x0C11); // GL_SCISSOR_TEST
        if f.mask_c != 0 {
            let m: extern "C" fn(u8, u8, u8, u8) = std::mem::transmute(f.mask_c);
            m(1, 1, 1, 1);
        }
        if f.mask_d != 0 {
            let m: extern "C" fn(u8) = std::mem::transmute(f.mask_d);
            m(1);
        }
        if f.mask_s != 0 {
            let m: extern "C" fn(u32) = std::mem::transmute(f.mask_s);
            m(0xff);
        }
        if f.cc != 0 {
            let m: extern "C" fn(f32, f32, f32, f32) = std::mem::transmute(f.cc);
            m(0.0, 0.0, 0.0, 1.0);
        }
        if f.cd != 0 {
            let m: extern "C" fn(f32) = std::mem::transmute(f.cd);
            m(1.0);
        }
        if f.cs != 0 {
            let m: extern "C" fn(i32) = std::mem::transmute(f.cs);
            m(0);
        }
        // COLOR | DEPTH | STENCIL
        clear(0x4000 | 0x0100 | 0x0400);
    }
}

impl FemtoVGSwPresentRendererAdapter {
    /// GPU drawing with a CPU copy to the framebuffer; on any problem, the
    /// software renderer on simpledrm as before
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        device_opener: &crate::DeviceOpener,
        requested_graphics_api: Option<&i_slint_core::graphics::RequestedGraphicsAPI>,
    ) -> Result<Box<dyn crate::fullscreenwindowadapter::FullscreenRenderer>, PlatformError> {
        // The session asks for software after a GPU session crashed
        if std::env::var_os("CHEIP_FORCE_SW").is_some() {
            // Tell the shell it is on the CPU after all: lite mode (instant
            // transitions, small redraws) instead of GPU-sized animations
            unsafe { std::env::set_var("CHEIP_RENDERER", "software") };
            return crate::renderer::sw::SoftwareRendererAdapter::new(
                device_opener,
                requested_graphics_api,
            );
        }
        match Self::try_new(device_opener) {
            Ok(r) => {
                unsafe { std::env::set_var("CHEIP_RENDERER", "gpu") };
                Ok(r)
            }
            Err(e) => {
                eprintln!("GPU readback to the framebuffer not available ({e}), using the software renderer");
                unsafe { std::env::set_var("CHEIP_RENDERER", "software") };
                crate::renderer::sw::SoftwareRendererAdapter::new(
                    device_opener,
                    requested_graphics_api,
                )
            }
        }
    }

    fn try_new(
        device_opener: &crate::DeviceOpener,
    ) -> Result<Box<dyn crate::fullscreenwindowadapter::FullscreenRenderer>, PlatformError> {
        let display = crate::display::swdisplay::new(device_opener, SWPRESENT_FORMATS)?;
        let (width, height) = display.size();
        let size = i_slint_core::api::PhysicalSize::new(width, height);

        let target = Rc::new(GbmTarget::new(width, height)?);
        let gl = GlContextWrapper::new(&target, width, height)?;
        let renderer = i_slint_renderer_femtovg::FemtoVGRenderer::new(gl)?;
        let presenter = display.clone().as_presenter();

        eprintln!(
            "Using FemtoVG OpenGL renderer on the GPU with a CPU copy to the framebuffer ({width}x{height})"
        );

        Ok(Box::new(Self { renderer, target, display, presenter, size }))
    }

    /// Copies the frame the GPU just rendered into the framebuffer the panel
    /// scans out, then tells the display the whole screen changed.
    fn present_frame(&self) -> Result<(), PlatformError> {
        let (width, height) = (self.size.width, self.size.height);
        let target = self.target.clone();
        self.display.map_back_buffer(&mut |pixels, _age, format| {
            // After the swap femtovg did at the end of render_transformed,
            // the frame is in the gbm surface's front buffer
            let bo = unsafe { target.gbm_surface.lock_front_buffer() }.map_err(
                |err| -> PlatformError {
                    format!("swpresent: could not lock the gbm front buffer: {err}").into()
                },
            )?;
            let mapped = bo.map(0, 0, width, height, |m| {
                copy_to_pixels(
                    m.buffer(),
                    m.stride() as usize,
                    pixels,
                    format,
                    width as usize,
                    height as usize,
                )
            });
            // Dropping the buffer releases it back to the gbm surface
            drop(bo);
            mapped.map_err(|e| -> PlatformError {
                format!("swpresent: could not map the rendered buffer: {e}").into()
            })?
        })?;
        self.display.set_damage(&[(0, 0, width as i32, height as i32)]);
        self.presenter.present()?;
        Ok(())
    }
}

impl crate::fullscreenwindowadapter::FullscreenRenderer for FemtoVGSwPresentRendererAdapter {
    fn as_core_renderer(&self) -> &dyn i_slint_core::renderer::Renderer {
        &self.renderer
    }

    fn render_and_present(
        &self,
        rotation: RenderingRotation,
    ) -> Result<DrawOutcome, PlatformError> {
        let _frame = super::frame_stats::Frame::start("femtovg-readback");
        // Adreno is a tiler: start from a fully cleared target
        gl_full_clear();
        let outcome = self.renderer.render_transformed(
            rotation.degrees(),
            rotation.translation_after_rotation(self.size),
            self.size,
        )?;
        if matches!(outcome, DrawOutcome::Success) {
            self.present_frame()?;
        }
        Ok(outcome)
    }

    fn size(&self) -> i_slint_core::api::PhysicalSize {
        self.size
    }
}

/// Copies the rows of the rendered buffer (XRGB8888, top row first) into the
/// mapped framebuffer, converting to the framebuffer's pixel format. The
/// framebuffer rows may be padded: its pitch comes from the slice length.
fn copy_to_pixels(
    src: &[u8],
    src_stride: usize,
    pixels: &mut [u8],
    format: drm::buffer::DrmFourcc,
    width: usize,
    height: usize,
) -> Result<(), PlatformError> {
    if width == 0 || height == 0 {
        return Ok(());
    }
    let row_bytes = width * 4;
    let dst_stride = pixels.len() / height;
    let src_need = src_stride.saturating_mul(height - 1).saturating_add(row_bytes);
    let dst_need = dst_stride.saturating_mul(height - 1).saturating_add(row_bytes);
    if src_stride < row_bytes
        || dst_stride < row_bytes
        || src.len() < src_need
        || pixels.len() < dst_need
    {
        return Err(format!(
            "swpresent: frame buffers too small (source {} bytes, stride {src_stride}; target {} bytes, stride {dst_stride}; {width}x{height})",
            src.len(),
            pixels.len()
        )
        .into());
    }
    match format {
        // XRGB8888 in memory: B G R X; the rendered buffer has the same layout
        drm::buffer::DrmFourcc::Xrgb8888 => {
            for y in 0..height {
                let s = &src[y * src_stride..y * src_stride + row_bytes];
                let d = &mut pixels[y * dst_stride..y * dst_stride + row_bytes];
                d.copy_from_slice(s);
            }
        }
        // ARGB8888 in memory: B G R A; the rendered buffer's fourth byte is
        // unused (XRGB), so give the framebuffer an opaque alpha
        drm::buffer::DrmFourcc::Argb8888 => {
            for y in 0..height {
                let s = &src[y * src_stride..y * src_stride + row_bytes];
                let d = &mut pixels[y * dst_stride..y * dst_stride + row_bytes];
                for (sp, dp) in s.chunks_exact(4).zip(d.chunks_exact_mut(4)) {
                    dp[0] = sp[0];
                    dp[1] = sp[1];
                    dp[2] = sp[2];
                    dp[3] = 0xff;
                }
            }
        }
        // BGRA8888 (fourcc BA24) in memory: A R G B
        drm::buffer::DrmFourcc::Bgra8888 => {
            for y in 0..height {
                let s = &src[y * src_stride..y * src_stride + row_bytes];
                let d = &mut pixels[y * dst_stride..y * dst_stride + row_bytes];
                for (sp, dp) in s.chunks_exact(4).zip(d.chunks_exact_mut(4)) {
                    dp[0] = 0xff;
                    dp[1] = sp[2];
                    dp[2] = sp[1];
                    dp[3] = sp[0];
                }
            }
        }
        _ => return Err(format!("swpresent: unsupported framebuffer format {format}").into()),
    }
    Ok(())
}
