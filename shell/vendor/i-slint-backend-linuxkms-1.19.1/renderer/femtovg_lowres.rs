// Cheip OS: optional low-resolution FemtoVG rendering.
//
// When CHEIP_FEMTOVG_SCALE is set to a value below 1 (for example 0.6), the
// on-screen frame is laid out and rasterized on a smaller pixel grid (the
// display size times that factor) and then upscaled into the scanout buffer
// in swap_buffers(). The FemtoVG renderer is told the same factor through
// set_lowres_scale(), so geometry, glyphs and cached textures are produced at
// the grid's own scale factor instead of being minified afterwards. The Slint
// window, logical coordinates, input mapping and layout are unchanged;
// offscreen snapshots keep the full window resolution.
//
// FemtoVG renders its "screen" target through glBindFramebuffer(FRAMEBUFFER, 0),
// so this module wraps that entry point to bind the grid-sized offscreen
// framebuffer instead, and then draws it over the real back buffer with a
// sharper upscale filter (bicubic Catmull-Rom, optionally followed by a
// contrast-adaptive sharpen).

use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

const GL_FALSE: u8 = 0;
const GL_FRAMEBUFFER: u32 = 0x8D40;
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
const GL_PACK_ALIGNMENT: u32 = 0x0D05;

const VS_SRC: &str = r#"
attribute vec2 a_pos;
varying vec2 v_uv;
void main() {
    v_uv = a_pos * 0.5 + 0.5;
    gl_Position = vec4(a_pos, 0.0, 1.0);
}
"#;

const FS_BILINEAR_SRC: &str = r#"
precision mediump float;
varying vec2 v_uv;
uniform sampler2D u_tex;
void main() {
    gl_FragColor = vec4(texture2D(u_tex, v_uv).rgb, 1.0);
}
"#;

const FS_BICUBIC_SRC: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_tex_size;
uniform vec2 u_out_size;
uniform float u_sharp;

vec4 cubic(float v) {
    vec4 n = vec4(1.0, 2.0, 3.0, 4.0) - v;
    vec4 s = n * n * n;
    float x = s.x;
    float y = s.y - 4.0 * s.x;
    float z = s.z - 4.0 * s.y + 6.0 * s.x;
    float w = 6.0 - x - y - z;
    return vec4(x, y, z, w) * (1.0 / 6.0);
}

vec3 bicubic(vec2 uv) {
    vec2 tex_size = u_tex_size;
    vec2 coords = uv * tex_size - 0.5;
    vec2 fxy = fract(coords);
    coords -= fxy;
    vec4 xcubic = cubic(fxy.x);
    vec4 ycubic = cubic(fxy.y);
    vec4 c = coords.xxyy + vec2(-0.5, 1.5).xyxy;
    vec4 s = vec4(xcubic.xz + xcubic.yw, ycubic.xz + ycubic.yw);
    vec4 offset = c + vec4(xcubic.yw, ycubic.yw) / s;
    offset *= (1.0 / tex_size).xxyy;
    vec3 sample0 = texture2D(u_tex, offset.xz).rgb;
    vec3 sample1 = texture2D(u_tex, offset.yz).rgb;
    vec3 sample2 = texture2D(u_tex, offset.xw).rgb;
    vec3 sample3 = texture2D(u_tex, offset.yw).rgb;
    float sx = s.x / (s.x + s.y);
    float sy = s.z / (s.z + s.w);
    return mix(mix(sample3, sample2, sx), mix(sample1, sample0, sx), sy);
}

void main() {
    vec3 c = bicubic(v_uv);
    if (u_sharp > 0.0) {
        vec2 px = 1.0 / u_out_size;
        vec3 n = texture2D(u_tex, v_uv + vec2(0.0, -px.y)).rgb;
        vec3 s = texture2D(u_tex, v_uv + vec2(0.0, px.y)).rgb;
        vec3 w = texture2D(u_tex, v_uv + vec2(-px.x, 0.0)).rgb;
        vec3 e = texture2D(u_tex, v_uv + vec2(px.x, 0.0)).rgb;
        vec3 mn = min(c, min(min(n, s), min(w, e)));
        vec3 mx = max(c, max(max(n, s), max(w, e)));
        vec3 blur = (n + s + w + e) * 0.25;
        c = clamp(c + (c - blur) * u_sharp, mn, mx);
    }
    gl_FragColor = vec4(c, 1.0);
}
"#;

const FS_SHARP_SRC: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_tex_size;
uniform vec2 u_out_size;
uniform float u_sharp;

void main() {
    vec3 c = texture2D(u_tex, v_uv).rgb;
    if (u_sharp > 0.0) {
        vec2 px = 1.0 / u_out_size;
        vec3 n = texture2D(u_tex, v_uv + vec2(0.0, -px.y)).rgb;
        vec3 s = texture2D(u_tex, v_uv + vec2(0.0, px.y)).rgb;
        vec3 w = texture2D(u_tex, v_uv + vec2(-px.x, 0.0)).rgb;
        vec3 e = texture2D(u_tex, v_uv + vec2(px.x, 0.0)).rgb;
        vec3 mn = min(c, min(min(n, s), min(w, e)));
        vec3 mx = max(c, max(max(n, s), max(w, e)));
        vec3 blur = (n + s + w + e) * 0.25;
        c = clamp(c + (c - blur) * u_sharp, mn, mx);
    }
    gl_FragColor = vec4(c, 1.0);
}
"#;

#[derive(Clone, Copy)]
struct Blit {
    fbo: u32,
    tex: u32,
    vbo: u32,
    attr: u32,
    prog: u32,
    u_tex_size: i32,
    u_out_size: i32,
    u_sharp: i32,
    low_w: f32,
    low_h: f32,
    full_w: u32,
    full_h: u32,
    sharp: f32,
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static FACTOR: Cell<f32> = const { Cell::new(0.0) };
    static LOW_FBO: Cell<u32> = const { Cell::new(0) };
    static ORIG_BIND_FB: Cell<usize> = const { Cell::new(0) };
    static BLIT: Cell<Option<Blit>> = const { Cell::new(None) };
}

struct Fns {
    bind_framebuffer: usize,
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
    uniform_1f: usize,
    uniform_2f: usize,
    gen_buffers: usize,
    bind_buffer: usize,
    buffer_data: usize,
    enable_vertex_attrib_array: usize,
    vertex_attrib_pointer: usize,
    disable_vertex_attrib_array: usize,
    draw_arrays: usize,
    disable: usize,
    read_pixels: usize,
    pixel_store_i: usize,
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

pub fn factor() -> f32 {
    FACTOR.get()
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
        uniform_1f: load(loader, c"glUniform1f"),
        uniform_2f: load(loader, c"glUniform2f"),
        gen_buffers: load(loader, c"glGenBuffers"),
        bind_buffer: load(loader, c"glBindBuffer"),
        buffer_data: load(loader, c"glBufferData"),
        enable_vertex_attrib_array: load(loader, c"glEnableVertexAttribArray"),
        vertex_attrib_pointer: load(loader, c"glVertexAttribPointer"),
        disable_vertex_attrib_array: load(loader, c"glDisableVertexAttribArray"),
        draw_arrays: load(loader, c"glDrawArrays"),
        disable: load(loader, c"glDisable"),
        read_pixels: load(loader, c"glReadPixels"),
        pixel_store_i: load(loader, c"glPixelStorei"),
    };
    if f.bind_framebuffer == 0
        || f.viewport_missing()
        || f.gen_framebuffers == 0
        || f.create_program == 0
        || f.draw_arrays == 0
    {
        eprintln!("femtovg lowres: required GL entry points not found");
        return false;
    }

    let filter = std::env::var("CHEIP_FEMTOVG_FILTER").unwrap_or_default();
    let sharp_env = std::env::var("CHEIP_FEMTOVG_SHARP")
        .ok()
        .and_then(|v| v.parse::<f32>().ok());
    // 0: bilinear (fastest), 1: bicubic Catmull-Rom, 2: bilinear + sharpen.
    let (mode, sharp) = match filter.as_str() {
        "bicubic" => (1u8, sharp_env.unwrap_or(0.35).clamp(0.0, 1.0)),
        "sharpen" => (2u8, sharp_env.unwrap_or(0.35).clamp(0.0, 1.0)),
        _ => (0u8, 0.0),
    };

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

        let compile = |ty: u32, src: &str| -> Option<u32> {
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
            let ptr = src.as_ptr() as *const c_char;
            let len = src.len() as i32;
            let ptrs = [ptr];
            let lens = [len];
            shader_source(shader, 1, ptrs.as_ptr(), lens.as_ptr());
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

        let vs = match compile(GL_VERTEX_SHADER, VS_SRC) {
            Some(s) => s,
            None => return false,
        };
        let fs = match compile(
            GL_FRAGMENT_SHADER,
            match mode {
                1 => FS_BICUBIC_SRC,
                2 => FS_SHARP_SRC,
                _ => FS_BILINEAR_SRC,
            },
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
        let u_tex_size = get_uniform_location(prog, c"u_tex_size".as_ptr());
        let u_out_size = get_uniform_location(prog, c"u_out_size".as_ptr());
        let u_sharp = get_uniform_location(prog, c"u_sharp".as_ptr());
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

        BLIT.set(Some(Blit {
            fbo,
            tex,
            vbo,
            attr: attr as u32,
            prog,
            u_tex_size,
            u_out_size,
            u_sharp,
            low_w: low_w as f32,
            low_h: low_h as f32,
            full_w,
            full_h,
            sharp,
        }));
        LOW_FBO.set(fbo);
        FACTOR.set(scale);
        ENABLED.set(true);
        eprintln!(
            "femtovg lowres: rendering {low_w}x{low_h}, upscaling to {full_w}x{full_h} ({}{})",
            match mode { 1 => "bicubic", _ => "bilinear" },
            if sharp > 0.0 { format!("+sharpen {sharp:.2}") } else { String::new() }
        );
        true
    };
    if result {
        let _ = FNS.set(f);
    }
    result
}

impl Fns {
    fn viewport_missing(&self) -> bool {
        self.active_texture == 0 || self.use_program == 0 || self.disable == 0
    }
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
    let _ = (full_w, full_h);
    unsafe {
        let bind_framebuffer: unsafe extern "C" fn(u32, u32) = std::mem::transmute(f.bind_framebuffer);
        let disable: unsafe extern "C" fn(u32) = std::mem::transmute(f.disable);
        let viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            std::mem::transmute(gles_sym(c"glViewport"));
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
        let uniform_2f: unsafe extern "C" fn(i32, f32, f32) = std::mem::transmute(f.uniform_2f);
        let uniform_1f: unsafe extern "C" fn(i32, f32) = std::mem::transmute(f.uniform_1f);

        bind_framebuffer(GL_FRAMEBUFFER, 0);
        disable(GL_BLEND);
        disable(GL_CULL_FACE);
        disable(GL_DEPTH_TEST);
        disable(GL_STENCIL_TEST);
        disable(GL_SCISSOR_TEST);
        viewport(0, 0, b.full_w as i32, b.full_h as i32);
        use_program(b.prog);
        if b.u_tex_size >= 0 {
            uniform_2f(b.u_tex_size, b.low_w, b.low_h);
        }
        if b.u_out_size >= 0 {
            uniform_2f(b.u_out_size, b.full_w as f32, b.full_h as f32);
        }
        if b.u_sharp >= 0 {
            uniform_1f(b.u_sharp, b.sharp);
        }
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

        maybe_dump(f, b);
    }
}

/// Debug helper for device testing: with CHEIP_FEMTOVG_DUMP=/tmp/frame.bmp
/// set, the next frame after `/tmp/cheip-shot.req` appears is read back from
/// the scanout buffer and written as an uncompressed 24-bit BMP.
fn maybe_dump(f: &Fns, b: Blit) {
    static PATH: OnceLock<Option<String>> = OnceLock::new();
    let Some(path) = PATH.get_or_init(|| std::env::var("CHEIP_FEMTOVG_DUMP").ok()) else {
        return;
    };
    if !std::path::Path::new("/tmp/cheip-shot.req").exists() {
        return;
    }
    let _ = std::fs::remove_file("/tmp/cheip-shot.req");
    let (w, h) = (b.full_w as usize, b.full_h as usize);
    let mut rgba = vec![0u8; w * h * 4];
    unsafe {
        let pixel_store_i: unsafe extern "C" fn(u32, i32) = std::mem::transmute(f.pixel_store_i);
        let read_pixels: unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, *mut c_void) =
            std::mem::transmute(f.read_pixels);
        pixel_store_i(GL_PACK_ALIGNMENT, 1);
        read_pixels(0, 0, w as i32, h as i32, GL_RGBA, GL_UNSIGNED_BYTE, rgba.as_mut_ptr() as *mut c_void);
    }
    let row = (w * 3 + 3) & !3;
    let img_size = row * h;
    let file_size = 54 + img_size;
    let mut out = Vec::with_capacity(file_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(img_size as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in 0..h {
        let src = &rgba[y * w * 4..(y + 1) * w * 4];
        for x in 0..w {
            out.push(src[x * 4 + 2]);
            out.push(src[x * 4 + 1]);
            out.push(src[x * 4]);
        }
        while (out.len() - 54) % row != 0 {
            out.push(0);
        }
    }
    let _ = std::fs::write(path, &out);
    eprintln!("femtovg lowres: wrote {path} ({w}x{h})");
}

/// Returns the wrapped symbol when FemtoVG's default framebuffer is redirected.
pub fn intercept(name: &CStr) -> Option<usize> {
    if name == c"glBindFramebuffer" {
        Some(wrapped_bind_framebuffer as usize)
    } else {
        None
    }
}

pub fn set_orig(name: &CStr, ptr: usize) {
    if name == c"glBindFramebuffer" && ORIG_BIND_FB.get() == 0 {
        ORIG_BIND_FB.set(ptr);
    }
}

unsafe extern "C" fn wrapped_bind_framebuffer(target: u32, framebuffer: u32) {
    let orig = ORIG_BIND_FB.get();
    if orig == 0 {
        return;
    }
    let f: unsafe extern "C" fn(u32, u32) = unsafe { std::mem::transmute(orig) };
    if ENABLED.get() && framebuffer == 0 && (target == GL_FRAMEBUFFER || target == GL_DRAW_FRAMEBUFFER) {
        let mapped = LOW_FBO.get();
        if mapped != 0 {
            unsafe { f(target, mapped) };
            return;
        }
    }
    unsafe { f(target, framebuffer) };
}