// Raven Live Native — Pure Rust GTK4/Cairo Animated AI Voice Orb (Gemini Live style)
// Offline pipeline: AoC mic (hw:0,8) -> whisper.cpp -> Qwen2.5-1.5B -> Piper IT TTS (CS35L41)

use std::cell::RefCell;
use std::f64::consts::PI;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.state { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.5px; }
.bubble {
    background-color: #101218;
    border: none;
    border-radius: 28px;
    padding: 18px 20px;
    font-size: 14px;
    color: #e6e9ef;
}
button.orb-btn {
    background-image: none;
    background-color: #f4f5f7;
    border: none;
    border-radius: 999px;
    color: #000000;
    font-size: 15px;
    font-weight: 700;
    letter-spacing: 0.3px;
    padding: 16px 32px;
    box-shadow: none;
    transition: all 140ms ease;
}
button.orb-btn:active { background-color: #cfd5e2; }
button.chip {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #d6dae3;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    padding: 10px 15px;
    box-shadow: none;
}
"#;

#[derive(Clone, Copy, PartialEq)]
enum OrbMode { Idle, Listening, Thinking, Speaking }

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;
type CairoT = c_void;
type CairoPattern = c_void;

const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;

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
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_size_request(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_set_sensitive(w: *mut GtkWidget, s: c_int);
    fn gtk_widget_queue_draw(w: *mut GtkWidget);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_wrap(l: *mut GtkWidget, wrap: c_int);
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
    fn gtk_style_context_add_provider_for_display(d: *mut GdkDisplay, p: *mut GtkStyleProvider, prio: c_uint);
}

#[link(name = "cairo")]
extern "C" {
    fn cairo_pattern_create_radial(cx0: c_double, cy0: c_double, r0: c_double, cx1: c_double, cy1: c_double, r1: c_double) -> *mut CairoPattern;
    fn cairo_pattern_add_color_stop_rgba(p: *mut CairoPattern, off: c_double, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_pattern_destroy(p: *mut CairoPattern);
    fn cairo_set_source(cr: *mut CairoT, p: *mut CairoPattern);
    fn cairo_set_source_rgba(cr: *mut CairoT, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_set_line_width(cr: *mut CairoT, w: c_double);
    fn cairo_set_line_cap(cr: *mut CairoT, cap: c_int);
    fn cairo_arc(cr: *mut CairoT, xc: c_double, yc: c_double, r: c_double, a1: c_double, a2: c_double);
    fn cairo_fill(cr: *mut CairoT);
    fn cairo_stroke(cr: *mut CairoT);
    fn cairo_move_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_line_to(cr: *mut CairoT, x: c_double, y: c_double);
}

#[link(name = "gio-2.0")]
extern "C" { fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int; }
#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(inst: *mut GObject, sig: *const c_char, cb: *const c_void, data: *mut c_void, destroy: *const c_void, flags: c_int) -> c_ulong;
    fn g_object_unref(o: *mut c_void);
}
#[link(name = "glib-2.0")]
extern "C" { fn g_timeout_add(interval: c_uint, cb: extern "C" fn(*mut c_void) -> c_int, data: *mut c_void) -> c_uint; }

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }

struct SharedUpdate {
    mode: Option<OrbMode>,
    state_text: Option<String>,
    reply_text: Option<String>,
    done: bool,
}

struct State {
    mode: OrbMode,
    t: f64,
    orb_area: *mut GtkWidget,
    state_lbl: *mut GtkWidget,
    reply_lbl: *mut GtkWidget,
    talk_btn: *mut GtkWidget,
    shared: Arc<Mutex<SharedUpdate>>,
    busy: bool,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

extern "C" fn draw_orb(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let cx = width as f64 * 0.5;
        let cy = height as f64 * 0.5;
        let base_r = (width.min(height) as f64) * 0.25;
        let t = st.t;

        let (r1, g1, b1, r2, g2, b2, amp, spd) = match st.mode {
            OrbMode::Idle => (0.94, 0.95, 0.97, 0.50, 0.54, 0.62, 0.05, 1.0),
            OrbMode::Listening => (1.0, 0.28, 0.22, 0.95, 0.96, 0.98, 0.16, 2.8),
            OrbMode::Thinking => (0.80, 0.86, 1.0, 0.45, 0.50, 0.62, 0.11, 3.6),
            OrbMode::Speaking => (0.96, 0.97, 0.99, 0.78, 0.86, 1.0, 0.18, 3.2),
        };
        let pulse = 1.0 + amp * (t * spd).sin();
        let r = base_r * pulse;

        unsafe {
            cairo_set_line_cap(cr, 1);
            // Outer pulsing halo rings
            for i in 0..3 {
                let ph = (t * spd * 0.45 + i as f64 * 0.9) % 2.7;
                let rr = base_r * (1.05 + ph * 0.48);
                let alpha = (1.0 - ph / 2.7).max(0.0) * 0.38;
                cairo_set_line_width(cr, 2.2);
                cairo_set_source_rgba(cr, r1, g1, b1, alpha);
                cairo_arc(cr, cx, cy, rr, 0.0, 2.0 * PI);
                cairo_stroke(cr);
            }

            // Orbiting arcs (extra dynamic when Thinking)
            let arc_count = if st.mode == OrbMode::Thinking { 3 } else { 2 };
            for i in 0..arc_count {
                let ang = t * (1.1 + i as f64 * 0.65) * (if i % 2 == 0 { 1.0 } else { -1.0 });
                let rr = base_r * (1.32 + i as f64 * 0.14);
                cairo_set_line_width(cr, 3.0);
                cairo_set_source_rgba(cr, r2, g2, b2, 0.65);
                cairo_arc(cr, cx, cy, rr, ang, ang + 1.15);
                cairo_stroke(cr);
            }

            // Soft glow gradient behind core
            let glow = cairo_pattern_create_radial(cx, cy, r * 0.2, cx, cy, r * 2.1);
            cairo_pattern_add_color_stop_rgba(glow, 0.0, r1, g1, b1, 0.45);
            cairo_pattern_add_color_stop_rgba(glow, 0.5, r2, g2, b2, 0.16);
            cairo_pattern_add_color_stop_rgba(glow, 1.0, 0.0, 0.0, 0.0, 0.0);
            cairo_set_source(cr, glow);
            cairo_arc(cr, cx, cy, r * 2.1, 0.0, 2.0 * PI);
            cairo_fill(cr);
            cairo_pattern_destroy(glow);

            // Glowing plasma core
            let ox = cx + r * 0.22 * (t * 0.9).cos();
            let oy = cy - r * 0.22 * (t * 0.7).sin();
            let core = cairo_pattern_create_radial(ox, oy, r * 0.05, cx, cy, r);
            cairo_pattern_add_color_stop_rgba(core, 0.0, 1.0, 1.0, 1.0, 0.92);
            cairo_pattern_add_color_stop_rgba(core, 0.35, r1, g1, b1, 0.95);
            cairo_pattern_add_color_stop_rgba(core, 1.0, r2, g2, b2, 0.85);
            cairo_set_source(cr, core);
            cairo_arc(cr, cx, cy, r, 0.0, 2.0 * PI);
            cairo_fill(cr);
            cairo_pattern_destroy(core);

            // Audio waveform bar across bottom of widget
            let bar_n = 24;
            let span = width as f64 * 0.62;
            let x0 = (width as f64 - span) * 0.5;
            let y0 = height as f64 * 0.88;
            cairo_set_line_width(cr, 3.0);
            for i in 0..bar_n {
                let frac = i as f64 / (bar_n - 1) as f64;
                let env = (frac * PI).sin();
                let wave = match st.mode {
                    OrbMode::Idle => 4.0 + 4.0 * env * (t * 1.5 + frac * 5.0).sin().abs(),
                    OrbMode::Listening => 6.0 + 20.0 * env * (t * 5.5 + frac * 9.0).sin().abs(),
                    OrbMode::Thinking => 6.0 + 14.0 * env * (t * 4.0 + frac * 7.0).cos().abs(),
                    OrbMode::Speaking => 6.0 + 26.0 * env * (t * 7.0 + frac * 11.0).sin().abs(),
                };
                let x = x0 + frac * span;
                cairo_set_source_rgba(cr, r1, g1, b1, 0.35 + 0.55 * env);
                cairo_move_to(cr, x, y0 - wave * 0.5);
                cairo_line_to(cr, x, y0 + wave * 0.5);
                cairo_stroke(cr);
            }
        }
    });
}

fn push_update(shared: &Arc<Mutex<SharedUpdate>>, mode: OrbMode, st: &str, reply: Option<String>, done: bool) {
    if let Ok(mut u) = shared.lock() {
        u.mode = Some(mode);
        u.state_text = Some(st.to_string());
        if let Some(r) = reply { u.reply_text = Some(r); }
        u.done = done;
    }
}

fn run_prompt_pipeline(shared: Arc<Mutex<SharedUpdate>>, custom_prompt: Option<String>) {
    let user_text = if let Some(p) = custom_prompt {
        p
    } else {
        push_update(&shared, OrbMode::Listening, "🎙 Sto ascoltando (4s)...", None, false);
        let _ = Command::new("arecord")
            .args(["-D", "plughw:0,8", "-f", "S16_LE", "-r", "48000", "-c", "1", "-d", "4", "/tmp/rl_mic_48k.wav"])
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
        let _ = Command::new("ffmpeg")
            .args(["-y", "-hide_banner", "-loglevel", "error", "-i", "/tmp/rl_mic_48k.wav", "-ar", "16000", "-ac", "1", "/tmp/rl_mic.wav"])
            .stdout(Stdio::null()).stderr(Stdio::null()).status();
        push_update(&shared, OrbMode::Thinking, "🧠 Trascrivo con Whisper...", None, false);
        let model = if std::path::Path::new("/root/models/ggml-base.bin").exists() {
            "/root/models/ggml-base.bin"
        } else {
            "/root/models/ggml-tiny.bin"
        };
        let w = Command::new("whisper-cli")
            .args(["-m", model, "-l", "it", "-nt", "-f", "/tmp/rl_mic.wav"])
            .output();
        let heard = w.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        if heard.is_empty() {
            push_update(&shared, OrbMode::Idle, "Pronto · tocca per parlare", Some("Non ho sentito parole chiare — riprova o tocca un chip!".into()), true);
            return;
        }
        heard
    };

    push_update(&shared, OrbMode::Thinking, "🧠 Qwen2.5-1.5B sta pensando...", Some(format!("Tu: \"{}\"", user_text)), false);
    let t0 = SystemTime::now();
    let out = Command::new("/usr/local/bin/raven-ai")
        .arg(&user_text)
        .output();
    let secs = t0.elapsed().map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let reply = out.ok()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() { String::from_utf8_lossy(&o.stderr).trim().to_string() } else { s }
        })
        .unwrap_or_else(|| "Errore esecuzione Raven AI.".into());
    let clean = reply.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(" ");
    let shown = if clean.is_empty() { "Ok!".to_string() } else { clean.clone() };

    push_update(&shared, OrbMode::Speaking, "🔊 Raven sta parlando...", Some(format!("Tu: {}\n\nRaven ({:.1}s): {}", user_text, secs, shown)), false);
    // Speak via existing raven-ai Piper pipeline if available
    let _ = fs::write("/tmp/rl_last_reply.txt", &shown);
    let _ = Command::new("sh").args(["-c", "command -v espeak-ng >/dev/null && espeak-ng -v it -s 155 \"$(cat /tmp/rl_last_reply.txt | head -c 260)\" --stdout | aplay -q -D plughw:0,5 2>/dev/null || true"]).status();
    thread::sleep(Duration::from_millis(300));
    push_update(&shared, OrbMode::Idle, "Pronto · tocca per parlare", None, true);
}

extern "C" fn poll_updates(_d: *mut c_void) -> c_int {
    let mut keep = true;
    ST.with(|s| {
        let mut binding = s.borrow_mut();
        let Some(st) = binding.as_mut() else { keep = false; return };
        let (m, txt, rep, done) = if let Ok(mut u) = st.shared.lock() {
            let res = (u.mode.take(), u.state_text.take(), u.reply_text.take(), u.done);
            u.done = false;
            res
        } else { (None, None, None, false) };
        if let Some(nm) = m { st.mode = nm; }
        unsafe {
            if let Some(t) = txt { gtk_label_set_text(st.state_lbl, cstr(&t).as_ptr()); }
            if let Some(r) = rep { gtk_label_set_text(st.reply_lbl, cstr(&r).as_ptr()); }
            if done {
                st.busy = false;
                gtk_widget_set_sensitive(st.talk_btn, 1);
                keep = false;
            }
        }
    });
    if keep { 1 } else { 0 }
}

fn start_job(prompt: Option<String>) {
    let shared_opt = ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            if st.busy { return None; }
            st.busy = true;
            unsafe { gtk_widget_set_sensitive(st.talk_btn, 0); }
            Some(Arc::clone(&st.shared))
        } else { None }
    });
    let Some(shared) = shared_opt else { return };
    thread::spawn(move || run_prompt_pipeline(shared, prompt));
    unsafe { g_timeout_add(120, poll_updates, std::ptr::null_mut()); }
}

extern "C" fn on_talk(_b: *mut GtkWidget, _d: *mut c_void) { start_job(None); }
extern "C" fn on_chip(_b: *mut GtkWidget, data: *mut c_void) {
    let p = match data as usize {
        0 => "Dimmi stato batteria e temperatura del telefono in una frase.",
        1 => "Quali sono i 3 vantaggi di avere Linux mainline su un telefono?",
        _ => "Saluta brevemente in italiano come un assistente futuristico.",
    };
    start_job(Some(p.into()));
}

extern "C" fn tick_orb(_d: *mut c_void) -> c_int {
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.t += 0.045;
            unsafe { gtk_widget_queue_draw(st.orb_area); }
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
        gtk_window_set_title(win, cstr("Raven Live").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 14);
        gtk_widget_set_margin_top(root, 20);
        gtk_widget_set_margin_bottom(root, 22);
        gtk_widget_set_margin_start(root, 18);
        gtk_widget_set_margin_end(root, 18);

        let title = gtk_label_new(cstr("Live").as_ptr());
        gtk_widget_add_css_class(title, cstr("title").as_ptr());
        gtk_box_append(root, title);

        let state_lbl = gtk_label_new(cstr("●  PRONTO  ·  OFFLINE").as_ptr());
        gtk_widget_add_css_class(state_lbl, cstr("state").as_ptr());
        gtk_box_append(root, state_lbl);

        let orb_area = gtk_drawing_area_new();
        gtk_widget_set_size_request(orb_area, -1, 340);
        gtk_widget_set_vexpand(orb_area, 1);
        gtk_drawing_area_set_draw_func(orb_area, draw_orb, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(root, orb_area);

        let reply_lbl = gtk_label_new(cstr("100% offline · Whisper + Qwen2.5 + CS35L41").as_ptr());
        gtk_widget_add_css_class(reply_lbl, cstr("bubble").as_ptr());
        gtk_label_set_wrap(reply_lbl, 1);
        gtk_box_append(root, reply_lbl);

        let chips = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        for (i, lbl) in [(0usize, "STATO"), (1, "LINUX"), (2, "SALUTO")] {
            let c = gtk_button_new_with_label(cstr(lbl).as_ptr());
            gtk_widget_add_css_class(c, cstr("chip").as_ptr());
            g_signal_connect_data(c, cstr("clicked").as_ptr(), on_chip as *const c_void, i as *mut c_void, std::ptr::null(), 0);
            gtk_box_append(chips, c);
        }
        gtk_box_append(root, chips);

        let talk_btn = gtk_button_new_with_label(cstr("●  Parla").as_ptr());
        gtk_widget_add_css_class(talk_btn, cstr("orb-btn").as_ptr());
        g_signal_connect_data(talk_btn, cstr("clicked").as_ptr(), on_talk as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, talk_btn);

        gtk_window_set_child(win, root);
        ST.with(|s| {
            *s.borrow_mut() = Some(State {
                mode: OrbMode::Idle, t: 0.0, orb_area, state_lbl, reply_lbl, talk_btn,
                shared: Arc::new(Mutex::new(SharedUpdate { mode: None, state_text: None, reply_text: None, done: false })),
                busy: false,
            });
        });
        g_timeout_add(33, tick_orb, std::ptr::null_mut());
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.live").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
