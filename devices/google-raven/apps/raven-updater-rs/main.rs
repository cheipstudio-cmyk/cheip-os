// Raven Updater Native — Dot Shell x Android 17 Read-Only Update Guard GUI
// Protects custom patches (cheip-shell v4, libgallium-26.3.3.so, boot_b) and runs Qwen analysis

use std::cell::RefCell;
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

const CSS: &str = r#"
window { background-color: #000000; color: #f4f5f7; font-family: "DejaVu Sans", sans-serif; }
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.card { background-color: #101218; border: none; border-radius: 30px; padding: 18px; }
.k { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.1px; }
.v { font-size: 15px; font-weight: 700; color: #f4f5f7; }
.ok { color: #b7f2d0; font-size: 13px; }
.log { font-size: 13px; color: #d6dae3; }
button.primary {
    background-image: none; background-color: #f4f5f7; border: none; border-radius: 999px;
    color: #000000; font-size: 14px; font-weight: 700; letter-spacing: 0.4px; padding: 15px 22px; box-shadow: none;
}
button.primary:disabled { background-color: #262a35; color: #757c8d; }
"#;

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;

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
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_set_sensitive(w: *mut GtkWidget, s: c_int);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_wrap(l: *mut GtkWidget, w: c_int);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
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
extern "C" { fn g_timeout_add(interval: c_uint, cb: extern "C" fn(*mut c_void) -> c_int, data: *mut c_void) -> c_uint; }

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }

struct State {
    btn: *mut GtkWidget,
    apply_btn: *mut GtkWidget,
    sub_lbl: *mut GtkWidget,
    log_lbl: *mut GtkWidget,
    pending: Arc<Mutex<Option<String>>>,
}
thread_local! { static ST: RefCell<Option<State>> = const { RefCell::new(None) }; }

extern "C" fn poll_check(_d: *mut c_void) -> c_int {
    let mut keep = true;
    ST.with(|s| {
        let mut binding = s.borrow_mut();
        let Some(st) = binding.as_mut() else { keep = false; return };
        let got = st.pending.lock().ok().and_then(|mut g| g.take());
        if let Some(txt) = got {
            unsafe {
                gtk_label_set_text(st.log_lbl, cstr(&txt).as_ptr());
                gtk_label_set_text(st.sub_lbl, cstr("●  CONTROLLO COMPLETATO").as_ptr());
                gtk_widget_set_sensitive(st.btn, 1);
                let has_safe = std::path::Path::new("/tmp/raven_safe_upgrade.sh").exists();
                gtk_widget_set_sensitive(st.apply_btn, if has_safe { 1 } else { 0 });
            }
            keep = false;
        }
    });
    if keep { 1 } else { 0 }
}

extern "C" fn on_check(_b: *mut GtkWidget, _d: *mut c_void) {
    let slot = ST.with(|s| {
        let b = s.borrow();
        let st = b.as_ref().unwrap();
        unsafe {
            gtk_widget_set_sensitive(st.btn, 0);
            gtk_label_set_text(st.sub_lbl, cstr("●  CONTROLLO UPSTREAM...").as_ptr());
            gtk_label_set_text(st.log_lbl, cstr("Controllo release GitHub, pacchetti Alpine e analisi sicurezza con Qwen 3B...").as_ptr());
        }
        Arc::clone(&st.pending)
    });
    thread::spawn(move || {
        let out = Command::new("/usr/local/bin/raven-update-check").output();
        let text = out.ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Nessun output dal controllo.".into());
        if let Ok(mut g) = slot.lock() { *g = Some(text); }
    });
    unsafe { g_timeout_add(150, poll_check, std::ptr::null_mut()); }
}

extern "C" fn on_apply(_b: *mut GtkWidget, _d: *mut c_void) {
    if !std::path::Path::new("/tmp/raven_safe_upgrade.sh").exists() {
        return;
    }
    let slot = ST.with(|s| {
        let b = s.borrow();
        let st = b.as_ref().unwrap();
        unsafe {
            gtk_widget_set_sensitive(st.btn, 0);
            gtk_widget_set_sensitive(st.apply_btn, 0);
            gtk_label_set_text(st.sub_lbl, cstr("●  AGGIORNO SICURI...").as_ptr());
            gtk_label_set_text(st.log_lbl, cstr("Esecuzione apk upgrade solo sui pacchetti sicuri...").as_ptr());
        }
        Arc::clone(&st.pending)
    });
    thread::spawn(move || {
        let out = Command::new("/bin/sh").arg("/tmp/raven_safe_upgrade.sh").output();
        let text = match out {
            Ok(o) => {
                let s = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                if o.status.success() {
                    let _ = std::fs::remove_file("/tmp/raven_safe_upgrade.sh");
                    format!("Aggiornamento sicuro completato!\n{}", s.trim())
                } else {
                    format!("Errore aggiornamento:\n{}", s.trim())
                }
            }
            Err(e) => format!("Errore avvio: {}", e),
        };
        if let Ok(mut g) = slot.lock() { *g = Some(text); }
    });
    unsafe { g_timeout_add(150, poll_check, std::ptr::null_mut()); }
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() { gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION); }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Updater").as_ptr());
        gtk_window_set_decorated(win, 0); gtk_window_maximize(win); gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 14);
        gtk_widget_set_margin_top(root, 20); gtk_widget_set_margin_bottom(root, 24);
        gtk_widget_set_margin_start(root, 18); gtk_widget_set_margin_end(root, 18);

        let t = gtk_label_new(cstr("Updater").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr()); gtk_label_set_xalign(t, 0.0);
        let sub_lbl = gtk_label_new(cstr("●  SOLO LETTURA  ·  PROTETTO").as_ptr());
        gtk_widget_add_css_class(sub_lbl, cstr("sub").as_ptr()); gtk_label_set_xalign(sub_lbl, 0.0);
        gtk_box_append(root, t); gtk_box_append(root, sub_lbl);

        let pcard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
        gtk_widget_add_css_class(pcard, cstr("card").as_ptr());
        let k1 = gtk_label_new(cstr("VERSIONE INSTALLATA").as_ptr());
        gtk_widget_add_css_class(k1, cstr("k").as_ptr()); gtk_label_set_xalign(k1, 0.0);
        let v1 = gtk_label_new(cstr("Cheip OS v0.6.49  ·  Raven v4").as_ptr());
        gtk_widget_add_css_class(v1, cstr("v").as_ptr()); gtk_label_set_xalign(v1, 0.0);
        let k2 = gtk_label_new(cstr("PATCH PROTETTE").as_ptr());
        gtk_widget_add_css_class(k2, cstr("k").as_ptr()); gtk_label_set_xalign(k2, 0.0);
        let ok = gtk_label_new(cstr("●  cheip-shell v4 (drawer + fifo + OLED 12)\n●  libgallium-26.3.3.so patchato\n●  kernel boot_b (camera-cma + haptics)\n●  Suite Raven Rust nativa").as_ptr());
        gtk_widget_add_css_class(ok, cstr("ok").as_ptr()); gtk_label_set_xalign(ok, 0.0); gtk_label_set_wrap(ok, 1);
        gtk_box_append(pcard, k1); gtk_box_append(pcard, v1); gtk_box_append(pcard, k2); gtk_box_append(pcard, ok);
        gtk_box_append(root, pcard);

        let lcard = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
        gtk_widget_add_css_class(lcard, cstr("card").as_ptr());
        gtk_widget_set_vexpand(lcard, 1);
        let k3 = gtk_label_new(cstr("ANALISI QWEN").as_ptr());
        gtk_widget_add_css_class(k3, cstr("k").as_ptr()); gtk_label_set_xalign(k3, 0.0);
        let log_lbl = gtk_label_new(cstr("Premi CONTROLLA per verificare se esistono release upstream e valutare i rischi sulle patch custom.").as_ptr());
        gtk_widget_add_css_class(log_lbl, cstr("log").as_ptr()); gtk_label_set_wrap(log_lbl, 1); gtk_label_set_xalign(log_lbl, 0.0);
        gtk_box_append(lcard, k3); gtk_box_append(lcard, log_lbl);
        gtk_box_append(root, lcard);

        let btn = gtk_button_new_with_label(cstr("CONTROLLA AGGIORNAMENTI").as_ptr());
        gtk_widget_add_css_class(btn, cstr("primary").as_ptr());
        g_signal_connect_data(btn, cstr("clicked").as_ptr(), on_check as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, btn);

        let apply_btn = gtk_button_new_with_label(cstr("APPLICA SICURI").as_ptr());
        gtk_widget_add_css_class(apply_btn, cstr("primary").as_ptr());
        gtk_widget_set_sensitive(apply_btn, 0);
        g_signal_connect_data(apply_btn, cstr("clicked").as_ptr(), on_apply as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, apply_btn);

        gtk_window_set_child(win, root);
        ST.with(|s| { *s.borrow_mut() = Some(State { btn, apply_btn, sub_lbl, log_lbl, pending: Arc::new(Mutex::new(None)) }); });
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.updater").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
