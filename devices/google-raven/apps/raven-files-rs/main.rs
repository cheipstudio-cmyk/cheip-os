// Raven Files Native — Pure Rust GTK4/Wayland AMOLED Touch File Manager

use std::cell::RefCell;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::path::{Path, PathBuf};

const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.path { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.0px; }
.chip {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #d6dae3;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    padding: 9px 14px;
    box-shadow: none;
    transition: all 140ms ease;
}
.chip:active {
    background-color: #f4f5f7;
    color: #000000;
}
.row-btn {
    background-image: none;
    background-color: #101218;
    border: none;
    border-radius: 24px;
    color: #f0f2f5;
    padding: 15px 18px;
    font-size: 14px;
    box-shadow: none;
    transition: all 120ms ease;
}
.row-btn:active {
    background-color: #1e222e;
}
.del-btn {
    background-image: none;
    background-color: #1f1417;
    border: none;
    border-radius: 999px;
    color: #ff6b6b;
    padding: 10px 14px;
    font-size: 12px;
    box-shadow: none;
}
.size { font-size: 11px; color: #6e7482; }
"#;

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;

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
    fn gtk_box_remove(b: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_widget_get_first_child(w: *mut GtkWidget) -> *mut GtkWidget;
    fn gtk_scrolled_window_new() -> *mut GtkWidget;
    fn gtk_scrolled_window_set_child(sw: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_scrolled_window_set_policy(sw: *mut GtkWidget, h: c_int, v: c_int);
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_hexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_string(p: *mut GtkCssProvider, s: *const c_char);
    fn gdk_display_get_default() -> *mut GdkDisplay;
    fn gtk_style_context_add_provider_for_display(
        d: *mut GdkDisplay, p: *mut GtkStyleProvider, prio: c_uint,
    );
}

#[link(name = "gio-2.0")]
extern "C" {
    fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int;
}

#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(
        inst: *mut GObject, sig: *const c_char, cb: *const c_void,
        data: *mut c_void, destroy: *const c_void, flags: c_int,
    ) -> c_ulong;
    fn g_object_unref(o: *mut c_void);
}

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }

fn fmt_size(b: u64) -> String {
    if b >= 1_073_741_824 { format!("{:.1} GB", b as f64 / 1_073_741_824.0) }
    else if b >= 1_048_576 { format!("{:.1} MB", b as f64 / 1_048_576.0) }
    else if b >= 1024 { format!("{:.0} KB", b as f64 / 1024.0) }
    else { format!("{} B", b) }
}

struct Entry { name: String, path: PathBuf, is_dir: bool, size: u64 }

struct State {
    cwd: PathBuf,
    entries: Vec<Entry>,
    list_box: *mut GtkWidget,
    path_lbl: *mut GtkWidget,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn list_dir(dir: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let md = fs::metadata(&p);
            let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
            let name = e.file_name().to_string_lossy().into_owned();
            out.push(Entry { name, path: p, is_dir, size });
        }
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

fn refresh() {
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { return };
        st.entries = list_dir(&st.cwd);
        unsafe {
            gtk_label_set_text(st.path_lbl, cstr(&st.cwd.to_string_lossy()).as_ptr());
            loop {
                let c = gtk_widget_get_first_child(st.list_box);
                if c.is_null() { break; }
                gtk_box_remove(st.list_box, c);
            }
            for (i, e) in st.entries.iter().enumerate() {
                let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
                gtk_widget_set_margin_bottom(row, 6);
                let icon = if e.is_dir { "📁" }
                    else if e.name.ends_with(".gguf") { "🧠" }
                    else if e.name.ends_with(".png") || e.name.ends_with(".jpg") { "🖼" }
                    else if e.name.ends_with(".json") { "📋" }
                    else { "📄" };
                let lbl = if e.is_dir {
                    format!("{}  {}", icon, e.name)
                } else {
                    format!("{}  {}  ·  {}", icon, e.name, fmt_size(e.size))
                };
                let btn = gtk_button_new_with_label(cstr(&lbl).as_ptr());
                gtk_widget_add_css_class(btn, cstr("row-btn").as_ptr());
                gtk_widget_set_hexpand(btn, 1);
                g_signal_connect_data(btn, cstr("clicked").as_ptr(), on_open as *const c_void, i as *mut c_void, std::ptr::null(), 0);
                gtk_box_append(row, btn);

                if !e.is_dir {
                    let del = gtk_button_new_with_label(cstr("🗑").as_ptr());
                    gtk_widget_add_css_class(del, cstr("del-btn").as_ptr());
                    g_signal_connect_data(del, cstr("clicked").as_ptr(), on_del as *const c_void, i as *mut c_void, std::ptr::null(), 0);
                    gtk_box_append(row, del);
                }
                gtk_box_append(st.list_box, row);
            }
        }
    });
}

extern "C" fn on_jump(_w: *mut GtkWidget, data: *mut c_void) {
    let target = match data as usize {
        0 => "/root/Pictures",
        1 => "/root/models",
        2 => "/root",
        _ => "/opt",
    };
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            if (data as usize) == 99 {
                if let Some(p) = st.cwd.parent() { st.cwd = p.to_path_buf(); }
            } else {
                st.cwd = PathBuf::from(target);
            }
        }
    });
    refresh();
}

extern "C" fn on_open(_w: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    let go_dir = ST.with(|s| {
        s.borrow().as_ref().and_then(|st| st.entries.get(idx)).and_then(|e| {
            if e.is_dir { Some(e.path.clone()) } else { None }
        })
    });
    if let Some(d) = go_dir {
        ST.with(|s| { if let Some(st) = s.borrow_mut().as_mut() { st.cwd = d; } });
        refresh();
    }
}

extern "C" fn on_del(_w: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    let p = ST.with(|s| s.borrow().as_ref().and_then(|st| st.entries.get(idx)).map(|e| e.path.clone()));
    if let Some(path) = p {
        let _ = fs::remove_file(path);
        refresh();
    }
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
        gtk_window_set_title(win, cstr("Raven Files").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
        gtk_widget_set_margin_top(root, 16);
        gtk_widget_set_margin_bottom(root, 16);
        gtk_widget_set_margin_start(root, 14);
        gtk_widget_set_margin_end(root, 14);

        let t = gtk_label_new(cstr("Files").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr());
        gtk_label_set_xalign(t, 0.0);
        let path_lbl = gtk_label_new(cstr("/root").as_ptr());
        gtk_widget_add_css_class(path_lbl, cstr("path").as_ptr());
        gtk_label_set_xalign(path_lbl, 0.0);
        gtk_box_append(root, t);
        gtk_box_append(root, path_lbl);

        let chips = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
        for (id, lbl) in [(99usize, "↑ Su"), (0, "🖼 Foto"), (1, "🧠 Modelli"), (2, "🏠 Home")] {
            let b = gtk_button_new_with_label(cstr(lbl).as_ptr());
            gtk_widget_add_css_class(b, cstr("chip").as_ptr());
            g_signal_connect_data(b, cstr("clicked").as_ptr(), on_jump as *const c_void, id as *mut c_void, std::ptr::null(), 0);
            gtk_box_append(chips, b);
        }
        gtk_box_append(root, chips);

        let sw = gtk_scrolled_window_new();
        gtk_scrolled_window_set_policy(sw, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
        gtk_widget_set_vexpand(sw, 1);
        let list_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        gtk_scrolled_window_set_child(sw, list_box);
        gtk_box_append(root, sw);

        gtk_window_set_child(win, root);
        ST.with(|s| {
            *s.borrow_mut() = Some(State {
                cwd: PathBuf::from("/root"),
                entries: Vec::new(),
                list_box,
                path_lbl,
            });
        });
        refresh();
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.files").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
