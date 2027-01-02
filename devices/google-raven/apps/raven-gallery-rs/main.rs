// Raven Gallery Native — Dot Shell x Android 17 OLED Photo Gallery (/root/Pictures)

use std::cell::RefCell;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::path::PathBuf;
use std::process::Command;

const PIC_DIR: &str = "/root/Pictures";
const CACHE_PPM: &str = "/tmp/rg_view.ppm";

const CSS: &str = r#"
window { background-color: #000000; color: #f4f5f7; font-family: "DejaVu Sans", sans-serif; }
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.card { background-color: #0d0f14; border: none; border-radius: 28px; padding: 10px; }
button.pill {
    background-image: none; background-color: #191c24; border: none; border-radius: 999px;
    color: #f4f5f7; font-size: 12px; font-weight: 700; letter-spacing: 0.6px; padding: 12px 18px; box-shadow: none;
}
button.pill:active { background-color: #f4f5f7; color: #000000; }
button.danger { background-color: #24161a; color: #ff6b6b; }
"#;

type GtkWidget = c_void;
type GObject = c_void;
type GApplication = c_void;
type GdkDisplay = c_void;
type GtkCssProvider = c_void;
type GtkStyleProvider = c_void;
type CairoT = c_void;
type CairoSurface = c_void;

const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;
const CAIRO_FORMAT_RGB24: c_int = 1;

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
    fn gtk_widget_queue_draw(w: *mut GtkWidget);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_drawing_area_new() -> *mut GtkWidget;
    fn gtk_drawing_area_set_draw_func(a: *mut GtkWidget, f: extern "C" fn(*mut GtkWidget, *mut CairoT, c_int, c_int, *mut c_void), d: *mut c_void, dr: *const c_void);
    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_string(p: *mut GtkCssProvider, s: *const c_char);
    fn gdk_display_get_default() -> *mut GdkDisplay;
    fn gtk_style_context_add_provider_for_display(d: *mut GdkDisplay, p: *mut GtkStyleProvider, prio: c_uint);
}
#[link(name = "cairo")]
extern "C" {
    fn cairo_image_surface_create_for_data(data: *mut u8, format: c_int, w: c_int, h: c_int, stride: c_int) -> *mut CairoSurface;
    fn cairo_surface_destroy(s: *mut CairoSurface);
    fn cairo_set_source_surface(cr: *mut CairoT, s: *mut CairoSurface, x: c_double, y: c_double);
    fn cairo_set_source_rgba(cr: *mut CairoT, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_save(cr: *mut CairoT);
    fn cairo_restore(cr: *mut CairoT);
    fn cairo_translate(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_scale(cr: *mut CairoT, sx: c_double, sy: c_double);
    fn cairo_paint(cr: *mut CairoT);
    fn cairo_rectangle(cr: *mut CairoT, x: c_double, y: c_double, w: c_double, h: c_double);
    fn cairo_fill(cr: *mut CairoT);
}
#[link(name = "gio-2.0")]
extern "C" { fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int; }
#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(i: *mut GObject, s: *const c_char, cb: *const c_void, d: *mut c_void, dr: *const c_void, f: c_int) -> c_ulong;
    fn g_object_unref(o: *mut c_void);
}

fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap() }

struct State {
    files: Vec<PathBuf>,
    idx: usize,
    w: usize,
    h: usize,
    bgra: Vec<u8>,
    area: *mut GtkWidget,
    meta_lbl: *mut GtkWidget,
}
thread_local! { static ST: RefCell<Option<State>> = const { RefCell::new(None) }; }

fn scan_pics() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(PIC_DIR) {
        for e in rd.flatten() {
            let p = e.path();
            if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                let el = ext.to_lowercase();
                if el == "png" || el == "jpg" || el == "jpeg" { v.push(p); }
            }
        }
    }
    v.sort_by(|a, b| b.cmp(a));
    v
}

fn load_current(st: &mut State) {
    st.bgra.clear(); st.w = 0; st.h = 0;
    let Some(p) = st.files.get(st.idx) else {
        unsafe { gtk_label_set_text(st.meta_lbl, cstr("●  NESSUNA FOTO IN /root/Pictures").as_ptr()); }
        return;
    };
    let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let sz_kb = fs::metadata(p).map(|m| m.len() / 1024).unwrap_or(0);
    let _ = Command::new("ffmpeg")
        .args(["-y", "-hide_banner", "-loglevel", "error", "-i", &p.to_string_lossy(), "-vf", "scale=720:-1", CACHE_PPM])
        .status();
    if let Ok(bytes) = fs::read(CACHE_PPM) {
        let mut nl = 0; let mut i = 0;
        while i < bytes.len() && nl < 3 { if bytes[i] == b'\n' { nl += 1; } i += 1; }
        let hdr = String::from_utf8_lossy(&bytes[..i]);
        let toks: Vec<&str> = hdr.split_whitespace().collect();
        if toks.len() >= 4 && toks[0] == "P6" {
            let w: usize = toks[1].parse().unwrap_or(0);
            let h: usize = toks[2].parse().unwrap_or(0);
            let rgb = &bytes[i..];
            if w > 0 && h > 0 && rgb.len() >= w * h * 3 {
                st.w = w; st.h = h;
                st.bgra.reserve(w * h * 4);
                for px in rgb[..w * h * 3].chunks_exact(3) {
                    st.bgra.push(px[2]); st.bgra.push(px[1]); st.bgra.push(px[0]); st.bgra.push(255);
                }
            }
        }
    }
    let meta = format!("●  {}/{}  ·  {}  ·  {} KB", st.idx + 1, st.files.len(), name, sz_kb);
    unsafe {
        gtk_label_set_text(st.meta_lbl, cstr(&meta).as_ptr());
        gtk_widget_queue_draw(st.area);
    }
}

extern "C" fn draw_photo(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { return };
        unsafe {
            cairo_set_source_rgba(cr, 0.04, 0.05, 0.07, 1.0);
            cairo_rectangle(cr, 0.0, 0.0, width as f64, height as f64);
            cairo_fill(cr);
            if st.w > 0 && st.h > 0 && !st.bgra.is_empty() {
                let surf = cairo_image_surface_create_for_data(st.bgra.as_mut_ptr(), CAIRO_FORMAT_RGB24, st.w as c_int, st.h as c_int, (st.w * 4) as c_int);
                let sc = (width as f64 / st.w as f64).min(height as f64 / st.h as f64);
                let ox = (width as f64 - st.w as f64 * sc) * 0.5;
                let oy = (height as f64 - st.h as f64 * sc) * 0.5;
                cairo_save(cr); cairo_translate(cr, ox, oy); cairo_scale(cr, sc, sc);
                cairo_set_source_surface(cr, surf, 0.0, 0.0); cairo_paint(cr);
                cairo_restore(cr); cairo_surface_destroy(surf);
            }
        }
    });
}

extern "C" fn on_nav(_b: *mut GtkWidget, data: *mut c_void) {
    ST.with(|s| {
        let mut b = s.borrow_mut();
        let Some(st) = b.as_mut() else { return };
        if st.files.is_empty() { return; }
        match data as usize {
            0 => st.idx = if st.idx == 0 { st.files.len() - 1 } else { st.idx - 1 },
            1 => st.idx = (st.idx + 1) % st.files.len(),
            2 => {
                let _ = fs::remove_file(&st.files[st.idx]);
                st.files = scan_pics();
                if st.idx >= st.files.len() && !st.files.is_empty() { st.idx = st.files.len() - 1; }
            }
            _ => { st.files = scan_pics(); st.idx = 0; }
        }
        load_current(st);
    });
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() { gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION); }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Gallery").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 14);
        gtk_widget_set_margin_top(root, 20); gtk_widget_set_margin_bottom(root, 22);
        gtk_widget_set_margin_start(root, 16); gtk_widget_set_margin_end(root, 16);

        let t = gtk_label_new(cstr("Gallery").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr());
        gtk_label_set_xalign(t, 0.0);
        let meta_lbl = gtk_label_new(cstr("●  /root/Pictures").as_ptr());
        gtk_widget_add_css_class(meta_lbl, cstr("sub").as_ptr());
        gtk_label_set_xalign(meta_lbl, 0.0);
        gtk_box_append(root, t); gtk_box_append(root, meta_lbl);

        let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        gtk_widget_add_css_class(card, cstr("card").as_ptr());
        gtk_widget_set_vexpand(card, 1);
        let area = gtk_drawing_area_new();
        gtk_widget_set_vexpand(area, 1);
        gtk_widget_set_size_request(area, -1, 560);
        gtk_drawing_area_set_draw_func(area, draw_photo, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(card, area);
        gtk_box_append(root, card);

        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
        gtk_box_set_homogeneous(row, 1);
        for (idx, lbl, danger) in [(0usize, "‹  PREC", false), (1, "SUCC  ›", false), (3, "↻", false), (2, "ELIMINA", true)] {
            let b = gtk_button_new_with_label(cstr(lbl).as_ptr());
            gtk_widget_add_css_class(b, cstr("pill").as_ptr());
            if danger { gtk_widget_add_css_class(b, cstr("danger").as_ptr()); }
            g_signal_connect_data(b, cstr("clicked").as_ptr(), on_nav as *const c_void, idx as *mut c_void, std::ptr::null(), 0);
            gtk_box_append(row, b);
        }
        gtk_box_append(root, row);

        gtk_window_set_child(win, root);
        let mut st = State { files: scan_pics(), idx: 0, w: 0, h: 0, bgra: Vec::new(), area, meta_lbl };
        load_current(&mut st);
        ST.with(|s| { *s.borrow_mut() = Some(st); });
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.gallery").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
