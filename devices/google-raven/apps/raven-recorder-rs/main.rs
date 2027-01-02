// Raven Recorder Native — Dot Shell x Android 17 Expressive AMOLED Voice Recorder
// AoC mic (hw:0,8) -> live animated Cairo waveform -> playback (CS35L41) -> Whisper offline transcription

use std::cell::RefCell;
use std::f64::consts::PI;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const REC_DIR: &str = "/root/Recordings";
const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.timer { font-size: 40px; font-weight: 700; color: #f8f9fb; letter-spacing: 1.2px; }
.card {
    background-color: #101218;
    border: none;
    border-radius: 30px;
    padding: 18px;
}
.transcript {
    background-color: #101218;
    border: none;
    border-radius: 26px;
    padding: 16px 18px;
    font-size: 14px;
    color: #e6e9ef;
}
button.rec-btn {
    background-image: none;
    background-color: #ff3b30;
    border: 4px solid #2c1618;
    border-radius: 999px;
    color: #ffffff;
    font-size: 16px;
    font-weight: 700;
    min-width: 82px;
    min-height: 82px;
    box-shadow: none;
    transition: all 120ms ease;
}
button.rec-btn.recording {
    background-color: #f8f9fb;
    border-color: #ff3b30;
    color: #000000;
}
button.pill {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #e6e9ef;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    padding: 11px 16px;
    box-shadow: none;
}
button.pill:active {
    background-color: #f4f5f7;
    color: #000000;
}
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

#[link(name = "gtk-4")]
extern "C" {
    fn gtk_application_new(id: *const c_char, flags: c_int) -> *mut GApplication;
    fn gtk_application_window_new(app: *mut GApplication) -> *mut GtkWidget;
    fn gtk_window_set_title(w: *mut GtkWidget, title: *const c_char);
    fn gtk_window_set_decorated(w: *mut GtkWidget, s: c_int);
    fn gtk_window_maximize(w: *mut GtkWidget);
    fn gtk_window_set_default_size(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_window_set_child(w: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_window_present(w: *mut GtkWidget);
    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_append(b: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_box_set_homogeneous(b: *mut GtkWidget, h: c_int);
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_halign(w: *mut GtkWidget, a: c_int);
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
    fn gtk_label_set_wrap(l: *mut GtkWidget, wrap: c_int);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_button_set_label(b: *mut GtkWidget, s: *const c_char);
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
    fn cairo_set_source_rgba(cr: *mut CairoT, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_set_line_width(cr: *mut CairoT, w: c_double);
    fn cairo_set_line_cap(cr: *mut CairoT, cap: c_int);
    fn cairo_move_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_line_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_stroke(cr: *mut CairoT);
    fn cairo_arc(cr: *mut CairoT, xc: c_double, yc: c_double, r: c_double, a1: c_double, a2: c_double);
    fn cairo_fill(cr: *mut CairoT);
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

struct State {
    recording: bool,
    child: Option<Child>,
    last_file: String,
    secs: f64,
    phase: f64,
    wave_area: *mut GtkWidget,
    timer_lbl: *mut GtkWidget,
    sub_lbl: *mut GtkWidget,
    rec_btn: *mut GtkWidget,
    transcript_lbl: *mut GtkWidget,
    pending_text: Arc<Mutex<Option<String>>>,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

extern "C" fn draw_wave(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let w = width as f64;
        let h = height as f64;
        let cy = h * 0.5;
        let bars = 36usize;
        let pad = 18.0;
        let span = (w - pad * 2.0).max(10.0);
        let step = span / (bars - 1) as f64;
        unsafe {
            cairo_set_line_cap(cr, 1);
            cairo_set_line_width(cr, 3.6);
            for i in 0..bars {
                let frac = i as f64 / (bars - 1) as f64;
                let env = (frac * PI).sin();
                let amp = if st.recording {
                    10.0 + (h * 0.36) * env * (st.phase * 3.4 + frac * 11.0).sin().abs()
                } else {
                    4.0 + 9.0 * env * (st.phase * 0.9 + frac * 5.0).sin().abs()
                };
                let x = pad + i as f64 * step;
                if st.recording {
                    cairo_set_source_rgba(cr, 1.0, 0.23, 0.19, 0.45 + 0.55 * env);
                } else {
                    cairo_set_source_rgba(cr, 0.92, 0.94, 0.97, 0.22 + 0.45 * env);
                }
                cairo_move_to(cr, x, cy - amp);
                cairo_line_to(cr, x, cy + amp);
                cairo_stroke(cr);
            }
            if st.recording {
                let a = 0.5 + 0.5 * (st.phase * 3.0).sin();
                cairo_set_source_rgba(cr, 1.0, 0.23, 0.19, a);
                cairo_arc(cr, w - 22.0, 18.0, 5.0, 0.0, 2.0 * PI);
                cairo_fill(cr);
            }
        }
    });
}

extern "C" fn on_record(_b: *mut GtkWidget, _d: *mut c_void) {
    let _ = fs::create_dir_all(REC_DIR);
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { return };
        if !st.recording {
            let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let path = format!("{}/rec_{}.wav", REC_DIR, ts);
            let child = Command::new("arecord")
                .args(["-D", "plughw:0,8", "-f", "S16_LE", "-r", "48000", "-c", "1", &path])
                .stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
            st.child = child;
            st.last_file = path;
            st.secs = 0.0;
            st.recording = true;
            unsafe {
                gtk_button_set_label(st.rec_btn, cstr("■").as_ptr());
                gtk_widget_add_css_class(st.rec_btn, cstr("recording").as_ptr());
                gtk_label_set_text(st.sub_lbl, cstr("●  REGISTRAZIONE  ·  AOC MIC").as_ptr());
            }
        } else {
            if let Some(mut c) = st.child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            st.recording = false;
            unsafe {
                gtk_button_set_label(st.rec_btn, cstr("●").as_ptr());
                gtk_widget_remove_css_class(st.rec_btn, cstr("recording").as_ptr());
                gtk_label_set_text(st.sub_lbl, cstr("●  SALVATO  ·  PRONTO").as_ptr());
            }
        }
    });
}

extern "C" fn on_play(_b: *mut GtkWidget, _d: *mut c_void) {
    let f = ST.with(|s| s.borrow().as_ref().map(|st| st.last_file.clone()).unwrap_or_default());
    if !f.is_empty() {
        let cmd = format!("killall aplay 2>/dev/null || true; /usr/local/bin/raven-audio-setup >/dev/null 2>&1 || true; aplay -q -D plughw:0,5 '{}' >/dev/null 2>&1 &", f);
        let _ = Command::new("sh").args(["-c", &cmd]).status();
    }
}

extern "C" fn on_transcribe(_b: *mut GtkWidget, _d: *mut c_void) {
    let (file, slot) = ST.with(|s| {
        if let Some(st) = s.borrow().as_ref() {
            unsafe { gtk_label_set_text(st.transcript_lbl, cstr("Trascrivo offline con Whisper...").as_ptr()); }
            (st.last_file.clone(), Arc::clone(&st.pending_text))
        } else { (String::new(), Arc::new(Mutex::new(None))) }
    });
    if file.is_empty() { return; }
    thread::spawn(move || {
        let _ = Command::new("ffmpeg")
            .args(["-y", "-hide_banner", "-loglevel", "error", "-i", &file, "-ar", "16000", "-ac", "1", "/tmp/rec_16k.wav"])
            .status();
        let model = if std::path::Path::new("/root/models/ggml-base.bin").exists() {
            "/root/models/ggml-base.bin"
        } else {
            "/root/models/ggml-tiny.bin"
        };
        let out = Command::new("whisper-cli")
            .args(["-m", model, "-l", "it", "-nt", "-f", "/tmp/rec_16k.wav"])
            .output();
        let text = out.ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Nessun parlato rilevato.".into());
        if let Ok(mut g) = slot.lock() { *g = Some(text); }
    });
}

extern "C" fn tick_anim(_d: *mut c_void) -> c_int {
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { return };
        st.phase += 0.04;
        if st.recording {
            st.secs += 0.04;
            let mins = (st.secs as u64) / 60;
            let sec = (st.secs as u64) % 60;
            let dec = ((st.secs * 10.0) as u64) % 10;
            unsafe { gtk_label_set_text(st.timer_lbl, cstr(&format!("{:02}:{:02}.{}", mins, sec, dec)).as_ptr()); }
        }
        let mut new_t = None;
        if let Ok(mut g) = st.pending_text.lock() { new_t = g.take(); }
        unsafe {
            if let Some(t) = new_t {
                gtk_label_set_text(st.transcript_lbl, cstr(&t).as_ptr());
            }
            gtk_widget_queue_draw(st.wave_area);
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
        gtk_window_set_title(win, cstr("Recorder").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 14);
        gtk_widget_set_margin_top(root, 20);
        gtk_widget_set_margin_bottom(root, 24);
        gtk_widget_set_margin_start(root, 18);
        gtk_widget_set_margin_end(root, 18);

        let t = gtk_label_new(cstr("Recorder").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr());
        gtk_label_set_xalign(t, 0.0);
        let sub_lbl = gtk_label_new(cstr("●  PRONTO  ·  WHISPER OFFLINE").as_ptr());
        gtk_widget_add_css_class(sub_lbl, cstr("sub").as_ptr());
        gtk_label_set_xalign(sub_lbl, 0.0);
        gtk_box_append(root, t);
        gtk_box_append(root, sub_lbl);

        let wcard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
        gtk_widget_add_css_class(wcard, cstr("card").as_ptr());
        gtk_widget_set_vexpand(wcard, 1);
        let timer_lbl = gtk_label_new(cstr("00:00.0").as_ptr());
        gtk_widget_add_css_class(timer_lbl, cstr("timer").as_ptr());
        gtk_box_append(wcard, timer_lbl);

        let wave_area = gtk_drawing_area_new();
        gtk_widget_set_size_request(wave_area, -1, 180);
        gtk_widget_set_vexpand(wave_area, 1);
        gtk_drawing_area_set_draw_func(wave_area, draw_wave, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(wcard, wave_area);
        gtk_box_append(root, wcard);

        let transcript_lbl = gtk_label_new(cstr("Registra un vocale e tocca TRASCRIVI.").as_ptr());
        gtk_widget_add_css_class(transcript_lbl, cstr("transcript").as_ptr());
        gtk_label_set_wrap(transcript_lbl, 1);
        gtk_label_set_xalign(transcript_lbl, 0.0);
        gtk_box_append(root, transcript_lbl);

        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
        gtk_box_set_homogeneous(row, 1);
        let play_btn = gtk_button_new_with_label(cstr("ASCOLTA").as_ptr());
        gtk_widget_add_css_class(play_btn, cstr("pill").as_ptr());
        g_signal_connect_data(play_btn, cstr("clicked").as_ptr(), on_play as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let tr_btn = gtk_button_new_with_label(cstr("TRASCRIVI").as_ptr());
        gtk_widget_add_css_class(tr_btn, cstr("pill").as_ptr());
        g_signal_connect_data(tr_btn, cstr("clicked").as_ptr(), on_transcribe as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(row, play_btn);
        gtk_box_append(row, tr_btn);
        gtk_box_append(root, row);

        let rec_btn = gtk_button_new_with_label(cstr("●").as_ptr());
        gtk_widget_add_css_class(rec_btn, cstr("rec-btn").as_ptr());
        gtk_widget_set_halign(rec_btn, 3);
        g_signal_connect_data(rec_btn, cstr("clicked").as_ptr(), on_record as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, rec_btn);

        gtk_window_set_child(win, root);
        ST.with(|s| {
            *s.borrow_mut() = Some(State {
                recording: false, child: None, last_file: String::new(), secs: 0.0, phase: 0.0,
                wave_area, timer_lbl, sub_lbl, rec_btn, transcript_lbl,
                pending_text: Arc::new(Mutex::new(None)),
            });
        });
        g_timeout_add(40, tick_anim, std::ptr::null_mut());
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.recorder").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
