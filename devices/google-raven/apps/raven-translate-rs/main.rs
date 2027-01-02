// Raven Translate Native — Dot Shell x Android 17 Offline Translator
// Voice (48kHz AoC -> Whisper base) or Text -> Qwen2.5-3B offline -> espeak-ng CS35L41 playback

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

const MODEL_3B: &str = "/root/models/qwen2.5-3b-instruct-q4_k_m.gguf";
const MODEL_15B: &str = "/root/models/qwen2.5-1.5b-instruct-q4_k_m.gguf";

const CSS: &str = r#"
window { background-color: #000000; color: #f4f5f7; font-family: "DejaVu Sans", sans-serif; }
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.card { background-color: #101218; border: none; border-radius: 30px; padding: 18px; }
.tv { background-color: #101218; color: #f4f5f7; font-size: 16px; }
.tv text { background-color: #101218; color: #f4f5f7; }
.out-lbl { font-size: 18px; font-weight: 600; color: #f8f9fb; }
button.chip {
    background-image: none; background-color: #191c24; border: none; border-radius: 999px;
    color: #d6dae3; font-size: 12px; font-weight: 700; letter-spacing: 0.7px; padding: 10px 14px; box-shadow: none;
}
button.chip.sel { background-color: #f4f5f7; color: #000000; }
button.primary {
    background-image: none; background-color: #f4f5f7; border: none; border-radius: 999px;
    color: #000000; font-size: 14px; font-weight: 700; padding: 15px 22px; box-shadow: none;
}
"#;

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GtkTextBuffer = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;

const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_WRAP_WORD_CHAR: c_int = 3;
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
    fn gtk_widget_set_size_request(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_remove_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_wrap(l: *mut GtkWidget, wrap: c_int);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_text_view_new() -> *mut GtkWidget;
    fn gtk_text_view_set_wrap_mode(tv: *mut GtkWidget, mode: c_int);
    fn gtk_text_view_get_buffer(tv: *mut GtkWidget) -> *mut GtkTextBuffer;
    fn gtk_text_buffer_set_text(buf: *mut GtkTextBuffer, t: *const c_char, l: c_int);
    fn gtk_text_buffer_get_start_iter(buf: *mut GtkTextBuffer, iter: *mut [u8; 80]);
    fn gtk_text_buffer_get_end_iter(buf: *mut GtkTextBuffer, iter: *mut [u8; 80]);
    fn gtk_text_buffer_get_text(buf: *mut GtkTextBuffer, s: *const [u8; 80], e: *const [u8; 80], h: c_int) -> *mut c_char;
    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_string(p: *mut GtkCssProvider, s: *const c_char);
    fn gdk_display_get_default() -> *mut GdkDisplay;
    fn gtk_style_context_add_provider_for_display(d: *mut GdkDisplay, p: *mut GtkStyleProvider, prio: c_uint);
}
#[link(name = "gio-2.0")]
extern "C" { fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int; }
#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(i: *mut GObject, s: *const c_char, cb: *const c_void, d: *mut c_void, dr: *const c_void, f: c_int) -> c_ulong;
    fn g_object_unref(o: *mut c_void);
}
#[link(name = "glib-2.0")]
extern "C" {
    fn g_free(mem: *mut c_void);
    fn g_timeout_add(interval: c_uint, cb: extern "C" fn(*mut c_void) -> c_int, data: *mut c_void) -> c_uint;
}

#[link(name = "c")]
extern "C" {
    fn openpty(am: *mut c_int, asl: *mut c_int, n: *mut c_char, t: *const c_void, w: *const c_void) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn fork() -> c_int;
    fn dup2(o: c_int, n: c_int) -> c_int;
    fn setsid() -> c_int;
    fn execv(p: *const c_char, a: *const *const c_char) -> c_int;
    fn _exit(s: c_int) -> !;
    fn waitpid(pid: c_int, st: *mut c_int, opt: c_int) -> c_int;
    fn read(fd: c_int, b: *mut c_void, c: usize) -> isize;
    fn kill(pid: c_int, sig: c_int) -> c_int;
}

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }

fn run_translate(text: &str, target: &str) -> String {
    let model = if Path::new(MODEL_3B).exists() { MODEL_3B } else { MODEL_15B };
    let sys = format!("Sei un traduttore offline. Traduci fedelmente in {}. Rispondi SOLO con la traduzione finale, senza virgolette né spiegazioni.", target);
    let args = vec![
        cstr("/usr/bin/llama-cli"), cstr("-m"), cstr(model),
        cstr("-t"), cstr("4"), cstr("-c"), cstr("512"), cstr("-n"), cstr("128"),
        cstr("--temp"), cstr("0.1"), cstr("--color"), cstr("off"),
        cstr("--no-display-prompt"), cstr("-st"),
        cstr("-sys"), cstr(&sys), cstr("-p"), cstr(text),
    ];
    let mut ptrs: Vec<*const c_char> = args.iter().map(|s| s.as_ptr()).collect();
    ptrs.push(std::ptr::null());
    let (mut master, mut slave) = (-1, -1);
    unsafe {
        if openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) != 0 { return "Errore PTY".into(); }
        let pid = fork();
        if pid == 0 {
            close(master); setsid(); dup2(slave, 0); dup2(slave, 1); dup2(slave, 2);
            if slave > 2 { close(slave); }
            execv(ptrs[0], ptrs.as_ptr()); _exit(127);
        }
        close(slave);
        let mut buf = Vec::new(); let mut ch = [0u8; 4096];
        loop {
            let n = read(master, ch.as_mut_ptr() as *mut c_void, ch.len());
            if n <= 0 { break; }
            buf.extend_from_slice(&ch[..n as usize]);
        }
        close(master); let mut st = 0; let _ = kill(pid, 15); waitpid(pid, &mut st, 0);
        let mut raw_buf = Vec::new();
        std::mem::swap(&mut buf, &mut raw_buf);
        let raw = String::from_utf8_lossy(&raw_buf).into_owned();
        let mut lines: Vec<String> = Vec::new();
        let mut after_prompt = false;
        for l in raw.lines() {
            let t = l.trim();
            if t.starts_with("> ") { after_prompt = true; continue; }
            if t.starts_with("[ Prompt:") || t == "Exiting..." { break; }
            if after_prompt && !t.is_empty() { lines.push(t.to_string()); }
        }
        if lines.is_empty() { raw.trim().to_string() } else { lines.join(" ") }
    }
}

struct State {
    lang_idx: usize,
    chips: [*mut GtkWidget; 4],
    tv: *mut GtkWidget,
    out_lbl: *mut GtkWidget,
    sub_lbl: *mut GtkWidget,
    last_out: String,
    pending: Arc<Mutex<Option<(String, bool)>>>, // (text, is_input)
}
thread_local! { static ST: RefCell<Option<State>> = const { RefCell::new(None) }; }

const LANGS: [(&str, &str, &str); 4] = [
    ("EN", "Inglese", "en"),
    ("ES", "Spagnolo", "es"),
    ("FR", "Francese", "fr"),
    ("DE", "Tedesco", "de"),
];

fn get_tv() -> String {
    ST.with(|s| {
        let binding = s.borrow();
        let Some(st) = binding.as_ref() else { return String::new() };
        unsafe {
            let buf = gtk_text_view_get_buffer(st.tv);
            let (mut a, mut b) = ([0u8; 80], [0u8; 80]);
            gtk_text_buffer_get_start_iter(buf, &mut a);
            gtk_text_buffer_get_end_iter(buf, &mut b);
            let p = gtk_text_buffer_get_text(buf, &a, &b, 0);
            if p.is_null() { return String::new(); }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            g_free(p as *mut c_void);
            out
        }
    })
}

extern "C" fn on_lang(_b: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.lang_idx = idx;
            unsafe {
                for (i, c) in st.chips.iter().enumerate() {
                    if i == idx { gtk_widget_add_css_class(*c, cstr("sel").as_ptr()); }
                    else { gtk_widget_remove_css_class(*c, cstr("sel").as_ptr()); }
                }
            }
        }
    });
}

extern "C" fn poll_res(_d: *mut c_void) -> c_int {
    let mut keep = true;
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { keep = false; return };
        let got = st.pending.lock().ok().and_then(|mut g| g.take());
        if let Some((txt, is_input)) = got {
            unsafe {
                if is_input {
                    let buf = gtk_text_view_get_buffer(st.tv);
                    gtk_text_buffer_set_text(buf, cstr(&txt).as_ptr(), -1);
                    gtk_label_set_text(st.sub_lbl, cstr("●  VOCE TRASCRITTA  ·  PRONTO").as_ptr());
                } else {
                    st.last_out = txt.clone();
                    gtk_label_set_text(st.out_lbl, cstr(&txt).as_ptr());
                    gtk_label_set_text(st.sub_lbl, cstr("●  OFFLINE  ·  FATTO").as_ptr());
                }
            }
            keep = false;
        }
    });
    if keep { 1 } else { 0 }
}

extern "C" fn on_translate(_b: *mut GtkWidget, _d: *mut c_void) {
    let txt = get_tv().trim().to_string();
    if txt.is_empty() { return; }
    let (target, slot) = ST.with(|s| {
        let b = s.borrow(); let st = b.as_ref().unwrap();
        unsafe { gtk_label_set_text(st.sub_lbl, cstr("●  TRADUCO IN LOCALE...").as_ptr()); }
        (LANGS[st.lang_idx].1, Arc::clone(&st.pending))
    });
    thread::spawn(move || {
        let res = run_translate(&txt, target);
        if let Ok(mut g) = slot.lock() { *g = Some((res, false)); }
    });
    unsafe { g_timeout_add(150, poll_res, std::ptr::null_mut()); }
}

extern "C" fn on_voice(_b: *mut GtkWidget, _d: *mut c_void) {
    let slot = ST.with(|s| {
        let b = s.borrow(); let st = b.as_ref().unwrap();
        unsafe { gtk_label_set_text(st.sub_lbl, cstr("●  ASCOLTO 4S...").as_ptr()); }
        Arc::clone(&st.pending)
    });
    thread::spawn(move || {
        let _ = Command::new("arecord").args(["-D", "plughw:0,8", "-f", "S16_LE", "-r", "48000", "-c", "1", "-d", "4", "/tmp/tr48.wav"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let _ = Command::new("ffmpeg").args(["-y", "-hide_banner", "-loglevel", "error", "-i", "/tmp/tr48.wav", "-ar", "16000", "-ac", "1", "/tmp/tr16.wav"]).status();
        let model = if Path::new("/root/models/ggml-base.bin").exists() { "/root/models/ggml-base.bin" } else { "/root/models/ggml-tiny.bin" };
        let out = Command::new("whisper-cli").args(["-m", model, "-l", "it", "-nt", "-f", "/tmp/tr16.wav"]).output();
        let heard = out.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        if let Ok(mut g) = slot.lock() { *g = Some((heard, true)); }
    });
    unsafe { g_timeout_add(150, poll_res, std::ptr::null_mut()); }
}

extern "C" fn on_speak(_b: *mut GtkWidget, _d: *mut c_void) {
    let (txt, voice) = ST.with(|s| {
        let b = s.borrow(); let st = b.as_ref().unwrap();
        (st.last_out.clone(), LANGS[st.lang_idx].2)
    });
    if !txt.is_empty() {
        let _ = Command::new("sh").args(["-c", &format!("killall aplay 2>/dev/null || true; /usr/local/bin/raven-audio-setup >/dev/null 2>&1 || true; espeak-ng -v {} -s 150 '{}' --stdout | aplay -q -D plughw:0,5 2>/dev/null &", voice, txt.replace('\'', ""))]).status();
    }
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() { gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION); }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Translate").as_ptr());
        gtk_window_set_decorated(win, 0); gtk_window_maximize(win); gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 14);
        gtk_widget_set_margin_top(root, 20); gtk_widget_set_margin_bottom(root, 22);
        gtk_widget_set_margin_start(root, 18); gtk_widget_set_margin_end(root, 18);

        let t = gtk_label_new(cstr("Translate").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr()); gtk_label_set_xalign(t, 0.0);
        let sub_lbl = gtk_label_new(cstr("●  OFFLINE  ·  WHISPER + QWEN 3B").as_ptr());
        gtk_widget_add_css_class(sub_lbl, cstr("sub").as_ptr()); gtk_label_set_xalign(sub_lbl, 0.0);
        gtk_box_append(root, t); gtk_box_append(root, sub_lbl);

        let lang_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_box_set_homogeneous(lang_row, 1);
        let mut chips = [std::ptr::null_mut(); 4];
        for (i, (code, _, _)) in LANGS.iter().enumerate() {
            let c = gtk_button_new_with_label(cstr(code).as_ptr());
            gtk_widget_add_css_class(c, cstr("chip").as_ptr());
            if i == 0 { gtk_widget_add_css_class(c, cstr("sel").as_ptr()); }
            g_signal_connect_data(c, cstr("clicked").as_ptr(), on_lang as *const c_void, i as *mut c_void, std::ptr::null(), 0);
            gtk_box_append(lang_row, c); chips[i] = c;
        }
        gtk_box_append(root, lang_row);

        let in_card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
        gtk_widget_add_css_class(in_card, cstr("card").as_ptr());
        let tv = gtk_text_view_new();
        gtk_text_view_set_wrap_mode(tv, GTK_WRAP_WORD_CHAR);
        gtk_widget_set_size_request(tv, -1, 130);
        gtk_widget_add_css_class(tv, cstr("tv").as_ptr());
        gtk_box_append(in_card, tv);
        let act_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_box_set_homogeneous(act_row, 1);
        let vbtn = gtk_button_new_with_label(cstr("●  VOCE").as_ptr());
        gtk_widget_add_css_class(vbtn, cstr("chip").as_ptr());
        g_signal_connect_data(vbtn, cstr("clicked").as_ptr(), on_voice as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let tbtn = gtk_button_new_with_label(cstr("TRADUCI").as_ptr());
        gtk_widget_add_css_class(tbtn, cstr("primary").as_ptr());
        g_signal_connect_data(tbtn, cstr("clicked").as_ptr(), on_translate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(act_row, vbtn); gtk_box_append(act_row, tbtn);
        gtk_box_append(in_card, act_row);
        gtk_box_append(root, in_card);

        let out_card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
        gtk_widget_add_css_class(out_card, cstr("card").as_ptr());
        gtk_widget_set_vexpand(out_card, 1);
        let out_lbl = gtk_label_new(cstr("Scrivi o parla in italiano...").as_ptr());
        gtk_widget_add_css_class(out_lbl, cstr("out-lbl").as_ptr());
        gtk_label_set_wrap(out_lbl, 1); gtk_label_set_xalign(out_lbl, 0.0);
        gtk_widget_set_vexpand(out_lbl, 1);
        gtk_box_append(out_card, out_lbl);
        let sbtn = gtk_button_new_with_label(cstr("ASCOLTA").as_ptr());
        gtk_widget_add_css_class(sbtn, cstr("chip").as_ptr());
        g_signal_connect_data(sbtn, cstr("clicked").as_ptr(), on_speak as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(out_card, sbtn);
        gtk_box_append(root, out_card);

        gtk_window_set_child(win, root);
        ST.with(|s| { *s.borrow_mut() = Some(State { lang_idx: 0, chips, tv, out_lbl, sub_lbl, last_out: String::new(), pending: Arc::new(Mutex::new(None)) }); });
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.translate").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
