// Cheip OS: optional low-resolution FemtoVG rendering.
//
// When CHEIP_FEMTOVG_SCALE is set to a value below 1 (for example 0.5), the
// FemtoVG scene is rendered into an offscreen framebuffer of that fraction of
// the display size and then upscaled into the scanout buffer in
// swap_buffers(). The Slint window, logical coordinates, input mapping and
// layout are unchanged: only the number of fragment shader invocations drops.
//
// FemtoVG resolves its GL entry points through get_proc_address(), so this
// module wraps glBindFramebuffer/glViewport/glScissor to redirect the default
// framebuffer to the offscreen one and to scale viewport and scissor
// rectangles by the same factor.

use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

const GL_FALSE: u8 = 0;
const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_READ_FRAMEBUFFER: u32 = 0x8CA8;
const GL_DRAW_FRAMEBUFFER: u32 = 0x8CA9;
const GL_RENDERBUFFER: u32 = 0x8D41;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_TEXTURE0: u32 = 0x84C0;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_FLOAT: u32 = 0x1406;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_TEXTURE_WRAP_S: u32 = 0x2802;
const GL_TEXTURE_WRAP_T: u32 = 0x2803;
const GL_LINEAR: i32 = 0x2601;
const GL_CLAMP_TO_EDGE: i32 = 0x812F;
const GL_STENCIL_INDEX8: u32 = 0x8D48;
const GL_STENCIL_ATTACHMENT: u32 = 0x8D20;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
const GL_VERTEX_SHADER: u32 = 0x8B31;
const GL_FRAGMENT_SHADER: u32 = 0x8B30;
const GL_COMPILE_STATUS: u32 = 0x8B81;
const GL_LINK_STATUS: u32 = 0x8B82;
const GL_ARRAY_BUFFER: u32 = 0x8892;
const GL_STATIC_DRAW: u32 = 0x88E4;
const GL_TRIANGLES: u32 = 0x0004;
const GL_BLEND: u32 = 0x0BE2;
const GL_CULL_FACE: u32 = 0x0B44;
const GL_DEPTH_TEST: u32 = 0x0B71;
const GL_STENCIL_TEST: u32 = 0x0B90;
const GL_SCISSOR_TEST: u32 = 0x0C11;

#[derive(Clone, Copy)]
struct Blit {
    fbo: u32,
    tex: u32,
    prog: u32,
    vbo: u32,
    attr: u32,
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static LOW_FBO: Cell<u32> = const { Cell::new(0) };
    static TRACKED_FB: Cell<u32> = const { Cell::new(0) };
    static SCALE_X: Cell<f32> = const { Cell::new(1.0) };
    static SCALE_Y: Cell<f32> = const { Cell::new(1.0) };
    static ORIG_BIND_FB: Cell<usize> = const { Cell::new(0) };
    static ORIG_VIEWPORT: Cell<usize> = const { Cell::new(0) };
    static ORIG_SCISSOR: Cell<usize> = const { Cell::new(0) };
    static BLIT: Cell<Option<Blit>> = const { Cell::new(None) };
}

struct Fns {
    bind_framebuffer: usize,
    viewport: usize,
    scissor: usize,
    active_texture: usize,
    bind_texture: usize,
    tex_parameteri: usize,
    tex_image_2d: usize,
    gen_textures: usize,
    gen_framebuffers: usize,
    framebuffer_texture_2d: usize,
    check_framebuffer_status: usize,
    gen_renderbuffers: usize,
    bind_renderbuffer: usize,
    renderbuffer_storage: usize,
    framebuffer_renderbuffer: usize,
    create_shader: usize,
    shader_source: usize,
    compile_shader: usize,
    get_shader_iv: usize,
    get_shader_info_log: usize,
    create_program: usize,
    attach_shader: usize,
    bind_attrib_location: usize,
    link_program: usize,
    get_program_iv: usize,
    get_program_info_log: usize,
    delete_shader: usize,
    use_program: usize,
    get_attrib_location: usize,
    get_uniform_location: usize,
    uniform_1i: usize,
    gen_buffers: usize,
    bind_buffer: usize,
    buffer_data: usize,
    enable_vertex_attrib_array: usize,
    vertex_attrib_pointer: usize,
    disable_vertex_attrib_array: usize,
    draw_arrays: usize,
    disable: usize,
    color_mask: usize,
}

static FNS: OnceLock<Fns> = OnceLock::new();

fn gles_sym(name: &CStr) -> usize {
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

fn load(loader: &dyn Fn(&CStr) -> *const c_void, name: &CStr) -> usize {
    let p = loader(name) as usize;
    if p != 0 { p } else { gles_sym(name) }
}

pub fn init(
    full_w: u32,
    full_h: u32,
    loader: &dyn Fn(&CStr) -> *const c_void,
) -> bool {
    let scale: f32 = std::env::var("CHEIP_FEMTOVG_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    if !(scale >= 0.2 && scale < 0.999) {
        return false;
    }
    if full_w == 0 || full_h == 0 {
        return false;
    }
    let low_w = ((full_w as f32 * scale).round() as u32).clamp(1, full_w);
    let low_h = ((full_h as f32 * scale).round() as u32).clamp(1, full_h);
    if low_w == full_w && low_h == full_h {
        return false;
    }

    let f = Fns {
        bind_framebuffer: load(loader, c"glBindFramebuffer"),
        viewport: load(loader, c"glViewport"),
        scissor: load(loader, c"glScissor"),
        active_texture: load(loader, c"glActiveTexture"),
        bind_texture: load(loader, c"glBindTexture"),
        tex_parameteri: load(loader, c"glTexParameteri"),
        tex_image_2d: load(loader, c"glTexImage2D"),
        gen_textures: load(loader, c"glGenTextures"),
        gen_framebuffers: load(loader, c"glGenFramebuffers"),
        framebuffer_texture_2d: load(loader, c"glFramebufferTexture2D"),
        check_framebuffer_status: load(loader, c"glCheckFramebufferStatus"),
        gen_renderbuffers: load(loader, c"glGenRenderbuffers"),
        bind_renderbuffer: load(loader, c"glBindRenderbuffer"),
        renderbuffer_storage: load(loader, c"glRenderbufferStorage"),
        framebuffer_renderbuffer: load(loader, c"glFramebufferRenderbuffer"),
        create_shader: load(loader, c"glCreateShader"),
        shader_source: load(loader, c"glShaderSource"),
        compile_shader: load(loader, c"glCompileShader"),
        get_shader_iv: load(loader, c"glGetShaderiv"),
        get_shader_info_log: load(loader, c"glGetShaderInfoLog"),
        create_program: load(loader, c"glCreateProgram"),
        attach_shader: load(loader, c"glAttachShader"),
        bind_attrib_location: load(loader, c"glBindAttribLocation"),
        link_program: load(loader, c"glLinkProgram"),
        get_program_iv: load(loader, c"glGetProgramiv"),
        get_program_info_log: load(loader, c"glGetProgramInfoLog"),
        delete_shader: load(loader, c"glDeleteShader"),
        use_program: load(loader, c"glUseProgram"),
        get_attrib_location: load(loader, c"glGetAttribLocation"),
        get_uniform_location: load(loader, c"glGetUniformLocation"),
        uniform_1i: load(loader, c"glUniform1i"),
        gen_buffers: load(loader, c"glGenBuffers"),
        bind_buffer: load(loader, c"glBindBuffer"),
        buffer_data: load(loader, c"glBufferData"),
        enable_vertex_attrib_array: load(loader, c"glEnableVertexAttribArray"),
        vertex_attrib_pointer: load(loader, c"glVertexAttribPointer"),
        disable_vertex_attrib_array: load(loader, c"glDisableVertexAttribArray"),
        draw_arrays: load(loader, c"glDrawArrays"),
        disable: load(loader, c"glDisable"),
        color_mask: load(loader, c"glColorMask"),
    };
    if f.bind_framebuffer == 0
        || f.viewport == 0
        || f.scissor == 0
        || f.gen_framebuffers == 0
        || f.create_program == 0
        || f.draw_arrays == 0
    {
        eprintln!("femtovg lowres: required GL entry points not found");
        return false;
    }

    let bind_framebuffer: unsafe extern "C" fn(u32, u32) = unsafe { std::mem::transmute(f.bind_framebuffer) };
    let result = unsafe {
        let gen_textures: unsafe extern "C" fn(i32, *mut u32) = std::mem::transmute(f.gen_textures);
        let active_texture: unsafe extern "C" fn(u32) = std::mem::transmute(f.active_texture);
        let bind_texture: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_texture);
        let tex_parameteri: unsafe extern "C" fn(u32, u32, i32) = std::mem::transmute(f.tex_parameteri);
        let tex_image_2d: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            std::mem::transmute(f.tex_image_2d);
        let gen_framebuffers: unsafe extern "C" fn(i32, *mut u32) = std::mem::transmute(f.gen_framebuffers);
        let framebuffer_texture_2d: unsafe extern "C" fn(u32, u32, u32, u32, i32) =
            std::mem::transmute(f.framebuffer_texture_2d);
        let check_framebuffer_status: unsafe extern "C" fn(u32) -> u32 =
            std::mem::transmute(f.check_framebuffer_status);
        let gen_renderbuffers: unsafe extern "C" fn(i32, *mut u32) = std::mem::transmute(f.gen_renderbuffers);
        let bind_renderbuffer: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_renderbuffer);
        let renderbuffer_storage: unsafe extern "C" fn(u32, u32, i32, i32) =
            std::mem::transmute(f.renderbuffer_storage);
        let framebuffer_renderbuffer: unsafe extern "C" fn(u32, u32, u32, u32) =
            std::mem::transmute(f.framebuffer_renderbuffer);

        let mut tex = 0u32;
        gen_textures(1, &mut tex);
        active_texture(GL_TEXTURE0);
        bind_texture(GL_TEXTURE_2D, tex);
        tex_parameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        tex_parameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        tex_parameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        tex_parameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        tex_image_2d(
            GL_TEXTURE_2D,
            0,
            GL_RGBA as i32,
            low_w as i32,
            low_h as i32,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            std::ptr::null(),
        );

        let mut fbo = 0u32;
        gen_framebuffers(1, &mut fbo);
        bind_framebuffer(GL_FRAMEBUFFER, fbo);
        framebuffer_texture_2d(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, tex, 0);

        let mut rbo = 0u32;
        gen_renderbuffers(1, &mut rbo);
        bind_renderbuffer(GL_RENDERBUFFER, rbo);
        renderbuffer_storage(GL_RENDERBUFFER, GL_STENCIL_INDEX8, low_w as i32, low_h as i32);
        framebuffer_renderbuffer(GL_FRAMEBUFFER, GL_STENCIL_ATTACHMENT, GL_RENDERBUFFER, rbo);
        let status = check_framebuffer_status(GL_FRAMEBUFFER);
        bind_renderbuffer(GL_RENDERBUFFER, 0);
        bind_framebuffer(GL_FRAMEBUFFER, 0);
        bind_texture(GL_TEXTURE_2D, 0);
        if status != GL_FRAMEBUFFER_COMPLETE {
            eprintln!("femtovg lowres: framebuffer incomplete (0x{status:x}), keeping full resolution");
            return false;
        }

        let compile = |ty: u32, src: &CStr| -> Option<u32> {
            let create_shader: unsafe extern "C" fn(u32) -> u32 = std::mem::transmute(f.create_shader);
            let shader_source: unsafe extern "C" fn(u32, i32, *const *const c_char, *const i32) =
                std::mem::transmute(f.shader_source);
            let compile_shader: unsafe extern "C" fn(u32) = std::mem::transmute(f.compile_shader);
            let get_shader_iv: unsafe extern "C" fn(u32, u32, *mut i32) = std::mem::transmute(f.get_shader_iv);
            let get_shader_info_log: unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char) =
                std::mem::transmute(f.get_shader_info_log);
            let shader = create_shader(ty);
            if shader == 0 {
                return None;
            }
            let ptr = src.as_ptr();
            let ptrs = [ptr];
            shader_source(shader, 1, ptrs.as_ptr(), std::ptr::null());
            compile_shader(shader);
            let mut ok = 0i32;
            get_shader_iv(shader, GL_COMPILE_STATUS, &mut ok);
            if ok == 0 {
                let mut log = [0 as c_char; 512];
                let mut written = 0i32;
                get_shader_info_log(shader, log.len() as i32, &mut written, log.as_mut_ptr());
                let text = CStr::from_ptr(log.as_ptr()).to_string_lossy();
                eprintln!("femtovg lowres: shader compile failed: {text}");
                return None;
            }
            Some(shader)
        };

        let vs = match compile(
            GL_VERTEX_SHADER,
            c"attribute vec2 a_pos; varying vec2 v_uv; void main() { v_uv = a_pos * 0.5 + 0.5; gl_Position = vec4(a_pos, 0.0, 1.0); }",
        ) {
            Some(s) => s,
            None => return false,
        };
        let fs = match compile(
            GL_FRAGMENT_SHADER,
            c"precision mediump float; varying vec2 v_uv; uniform sampler2D u_tex; void main() { gl_FragColor = texture2D(u_tex, v_uv); }",
        ) {
            Some(s) => s,
            None => return false,
        };

        let create_program: unsafe extern "C" fn() -> u32 = std::mem::transmute(f.create_program);
        let attach_shader: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.attach_shader);
        let bind_attrib_location: unsafe extern "C" fn(u32, u32, *const c_char) =
            std::mem::transmute(f.bind_attrib_location);
        let link_program: unsafe extern "C" fn(u32) = std::mem::transmute(f.link_program);
        let get_program_iv: unsafe extern "C" fn(u32, u32, *mut i32) = std::mem::transmute(f.get_program_iv);
        let get_program_info_log: unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char) =
            std::mem::transmute(f.get_program_info_log);
        let delete_shader: unsafe extern "C" fn(u32) = std::mem::transmute(f.delete_shader);
        let use_program: unsafe extern "C" fn(u32) = std::mem::transmute(f.use_program);
        let get_attrib_location: unsafe extern "C" fn(u32, *const c_char) -> i32 =
            std::mem::transmute(f.get_attrib_location);
        let get_uniform_location: unsafe extern "C" fn(u32, *const c_char) -> i32 =
            std::mem::transmute(f.get_uniform_location);
        let uniform_1i: unsafe extern "C" fn(i32, i32) = std::mem::transmute(f.uniform_1i);

        let prog = create_program();
        attach_shader(prog, vs);
        attach_shader(prog, fs);
        bind_attrib_location(prog, 0, c"a_pos".as_ptr());
        link_program(prog);
        let mut linked = 0i32;
        get_program_iv(prog, GL_LINK_STATUS, &mut linked);
        if linked == 0 {
            let mut log = [0 as c_char; 512];
            let mut written = 0i32;
            get_program_info_log(prog, log.len() as i32, &mut written, log.as_mut_ptr());
            let text = CStr::from_ptr(log.as_ptr()).to_string_lossy();
            eprintln!("femtovg lowres: program link failed: {text}");
            return false;
        }
        delete_shader(vs);
        delete_shader(fs);
        let attr = get_attrib_location(prog, c"a_pos".as_ptr());
        if attr < 0 {
            eprintln!("femtovg lowres: attribute not found");
            return false;
        }
        let uniform = get_uniform_location(prog, c"u_tex".as_ptr());
        if uniform < 0 {
            eprintln!("femtovg lowres: uniform not found");
            return false;
        }
        use_program(prog);
        uniform_1i(uniform, 0);

        let gen_buffers: unsafe extern "C" fn(i32, *mut u32) = std::mem::transmute(f.gen_buffers);
        let bind_buffer: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_buffer);
        let buffer_data: unsafe extern "C" fn(u32, isize, *const c_void, u32) =
            std::mem::transmute(f.buffer_data);
        let mut vbo = 0u32;
        gen_buffers(1, &mut vbo);
        bind_buffer(GL_ARRAY_BUFFER, vbo);
        let verts: [f32; 12] = [
            -1.0, -1.0, 1.0, -1.0, -1.0, 1.0,
            -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
        ];
        buffer_data(
            GL_ARRAY_BUFFER,
            std::mem::size_of_val(&verts) as isize,
            verts.as_ptr() as *const c_void,
            GL_STATIC_DRAW,
        );
        bind_buffer(GL_ARRAY_BUFFER, 0);
        use_program(0);

        BLIT.set(Some(Blit { fbo, tex, prog, vbo, attr: attr as u32 }));
        LOW_FBO.set(fbo);
        TRACKED_FB.set(0);
        SCALE_X.set(low_w as f32 / full_w as f32);
        SCALE_Y.set(low_h as f32 / full_h as f32);
        ENABLED.set(true);
        eprintln!(
            "femtovg lowres: rendering {low_w}x{low_h}, upscaling to {full_w}x{full_h}"
        );
        true
    };
    if result {
        let _ = FNS.set(f);
    }
    result
}

pub fn enabled() -> bool {
    ENABLED.get()
}

pub fn blit(full_w: u32, full_h: u32) {
    if !ENABLED.get() {
        return;
    }
    let Some(f) = FNS.get() else { return };
    let Some(b) = BLIT.get() else { return };
    unsafe {
        let bind_framebuffer: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_framebuffer);
        let disable: unsafe extern "C" fn(u32) = std::mem::transmute(f.disable);
        let color_mask: unsafe extern "C" fn(u8, u8, u8, u8) = std::mem::transmute(f.color_mask);
        let viewport: unsafe extern "C" fn(i32, i32, i32, i32) = std::mem::transmute(f.viewport);
        let use_program: unsafe extern "C" fn(u32) = std::mem::transmute(f.use_program);
        let active_texture: unsafe extern "C" fn(u32) = std::mem::transmute(f.active_texture);
        let bind_texture: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_texture);
        let bind_buffer: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_buffer);
        let enable_attrib: unsafe extern "C" fn(u32) = std::mem::transmute(f.enable_vertex_attrib_array);
        let disable_attrib: unsafe extern "C" fn(u32) =
            std::mem::transmute(f.disable_vertex_attrib_array);
        let attrib_pointer: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            std::mem::transmute(f.vertex_attrib_pointer);
        let draw_arrays: unsafe extern "C" fn(u32, i32, i32) = std::mem::transmute(f.draw_arrays);

        bind_framebuffer(GL_FRAMEBUFFER, 0);
        disable(GL_BLEND);
        disable(GL_CULL_FACE);
        disable(GL_DEPTH_TEST);
        disable(GL_STENCIL_TEST);
        disable(GL_SCISSOR_TEST);
        color_mask(1, 1, 1, 1);
        viewport(0, 0, full_w as i32, full_h as i32);
        use_program(b.prog);
        active_texture(GL_TEXTURE0);
        bind_texture(GL_TEXTURE_2D, b.tex);
        bind_buffer(GL_ARRAY_BUFFER, b.vbo);
        enable_attrib(b.attr);
        attrib_pointer(b.attr, 2, GL_FLOAT, GL_FALSE, 0, std::ptr::null());
        draw_arrays(GL_TRIANGLES, 0, 6);
        disable_attrib(b.attr);
        bind_buffer(GL_ARRAY_BUFFER, 0);
        bind_texture(GL_TEXTURE_2D, 0);
        use_program(0);
        TRACKED_FB.set(0);
    }
}

/// Returns the wrapped symbol when FemtoVG's default framebuffer is redirected.
pub fn intercept(name: &CStr) -> Option<usize> {
    if name == c"glBindFramebuffer" {
        Some(wrapped_bind_framebuffer as usize)
    } else if name == c"glViewport" {
        Some(wrapped_viewport as usize)
    } else if name == c"glScissor" {
        Some(wrapped_scissor as usize)
    } else {
        None
    }
}

pub fn set_orig(name: &CStr, ptr: usize) {
    if name == c"glBindFramebuffer" {
        if ORIG_BIND_FB.get() == 0 {
            ORIG_BIND_FB.set(ptr);
        }
    } else if name == c"glViewport" {
        if ORIG_VIEWPORT.get() == 0 {
            ORIG_VIEWPORT.set(ptr);
        }
    } else if name == c"glScissor" {
        if ORIG_SCISSOR.get() == 0 {
            ORIG_SCISSOR.set(ptr);
        }
    }
}

fn scale_rect(x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    let sx = SCALE_X.get();
    let sy = SCALE_Y.get();
    let x0 = (x as f32 * sx).round() as i32;
    let y0 = (y as f32 * sy).round() as i32;
    let x1 = ((x + w) as f32 * sx).round() as i32;
    let y1 = ((y + h) as f32 * sy).round() as i32;
    (x0, y0, std::cmp::max(0, x1 - x0), std::cmp::max(0, y1 - y0))
}

unsafe extern "C" fn wrapped_bind_framebuffer(target: u32, framebuffer: u32) {
    let orig = ORIG_BIND_FB.get();
    if orig == 0 {
        return;
    }
    let f: unsafe extern "C" fn(u32, u32) = unsafe { std::mem::transmute(orig) };
    if ENABLED.get() && (target == GL_FRAMEBUFFER || target == GL_DRAW_FRAMEBUFFER) {
        let mapped = if framebuffer == 0 { LOW_FBO.get() } else { framebuffer };
        TRACKED_FB.set(mapped);
        unsafe { f(target, mapped) };
        return;
    }
    unsafe { f(target, framebuffer) };
}

unsafe extern "C" fn wrapped_viewport(x: i32, y: i32, w: i32, h: i32) {
    let orig = ORIG_VIEWPORT.get();
    if orig == 0 {
        return;
    }
    let f: unsafe extern "C" fn(i32, i32, i32, i32) = unsafe { std::mem::transmute(orig) };
    if ENABLED.get() && LOW_FBO.get() != 0 && TRACKED_FB.get() == LOW_FBO.get() {
        let (x, y, w, h) = scale_rect(x, y, w, h);
        unsafe { f(x, y, w.max(1), h.max(1)) };
    } else {
        unsafe { f(x, y, w, h) };
    }
}

unsafe extern "C" fn wrapped_scissor(x: i32, y: i32, w: i32, h: i32) {
    let orig = ORIG_SCISSOR.get();
    if orig == 0 {
        return;
    }
    let f: unsafe extern "C" fn(i32, i32, i32, i32) = unsafe { std::mem::transmute(orig) };
    if ENABLED.get() && LOW_FBO.get() != 0 && TRACKED_FB.get() == LOW_FBO.get() {
        let (x, y, w, h) = scale_rect(x, y, w, h);
        unsafe { f(x, y, w, h) };
    } else {
        unsafe { f(x, y, w, h) };
    }
}