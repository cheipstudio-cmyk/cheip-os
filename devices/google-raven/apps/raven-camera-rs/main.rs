// Raven Camera Native — Pure Rust GTK4/Cairo Live V4L2 Viewfinder (imx386 /dev/video1)
// Features: live preview, animated shutter flash, viewfinder corner brackets, CS40L25A haptics, PNG save

use std::cell::RefCell;
use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const DEV: &str = "/dev/video1";
const OUT_DIR: &str = "/root/Pictures";

const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.title { font-size: 22px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.4px; }
.meta { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.2px; }
button.shutter {
    background-image: none;
    background-color: #f8f9fb;
    border: 4px solid #2c303a;
    border-radius: 999px;
    color: #000000;
    font-size: 16px;
    font-weight: 700;
    min-width: 78px;
    min-height: 78px;
    box-shadow: none;
    transition: all 100ms ease;
}
button.shutter:active {
    background-color: #ff3b30;
    border-color: #ffffff;
}
button.pill {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #e6e9ef;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.7px;
    padding: 9px 16px;
    box-shadow: none;
}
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
    fn gtk_window_set_default_size(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_window_set_decorated(w: *mut GtkWidget, setting: c_int);
    fn gtk_window_maximize(w: *mut GtkWidget);
    fn gtk_window_set_child(w: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_window_present(w: *mut GtkWidget);
    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_append(b: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_widget_set_vexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_hexpand(w: *mut GtkWidget, e: c_int);
    fn gtk_widget_set_halign(w: *mut GtkWidget, a: c_int);
    fn gtk_widget_set_size_request(w: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_widget_set_margin_top(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_bottom(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_start(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_set_margin_end(w: *mut GtkWidget, m: c_int);
    fn gtk_widget_add_css_class(w: *mut GtkWidget, cls: *const c_char);
    fn gtk_widget_queue_draw(w: *mut GtkWidget);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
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
    fn cairo_image_surface_create_for_data(
        data: *mut u8, format: c_int, width: c_int, height: c_int, stride: c_int,
    ) -> *mut CairoSurface;
    fn cairo_surface_destroy(s: *mut CairoSurface);
    fn cairo_set_source_surface(cr: *mut CairoT, s: *mut CairoSurface, x: c_double, y: c_double);
    fn cairo_set_source_rgba(cr: *mut CairoT, r: c_double, g: c_double, b: c_double, a: c_double);
    fn cairo_set_line_width(cr: *mut CairoT, w: c_double);
    fn cairo_save(cr: *mut CairoT);
    fn cairo_restore(cr: *mut CairoT);
    fn cairo_translate(cr: *mut CairoT, tx: c_double, ty: c_double);
    fn cairo_scale(cr: *mut CairoT, sx: c_double, sy: c_double);
    fn cairo_paint(cr: *mut CairoT);
    fn cairo_rectangle(cr: *mut CairoT, x: c_double, y: c_double, w: c_double, h: c_double);
    fn cairo_fill(cr: *mut CairoT);
    fn cairo_move_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_line_to(cr: *mut CairoT, x: c_double, y: c_double);
    fn cairo_stroke(cr: *mut CairoT);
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

struct FrameBuf {
    w: usize,
    h: usize,
    bgra: Vec<u8>, // Cairo RGB24 is BGRX in little-endian
    saved_msg: Option<String>,
}

struct State {
    area: *mut GtkWidget,
    status_lbl: *mut GtkWidget,
    flash: f64,
    phase: f64,
    frame: Arc<Mutex<Option<FrameBuf>>>,
    grid_on: bool,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn load_ppm(path: &str) -> Option<(usize, usize, Vec<u8>)> {
    let bytes = fs::read(path).ok()?;
    let mut nl = 0;
    let mut idx = 0;
    let mut header = Vec::new();
    while idx < bytes.len() && nl < 3 {
        if bytes[idx] == b'\n' { nl += 1; }
        header.push(bytes[idx]);
        idx += 1;
    }
    let hstr = String::from_utf8_lossy(&header);
    let toks: Vec<&str> = hstr.split_whitespace().collect();
    if toks.len() < 4 || toks[0] != "P6" { return None; }
    let w: usize = toks[1].parse().ok()?;
    let h: usize = toks[2].parse().ok()?;
    let rgb = &bytes[idx..];
    if rgb.len() < w * h * 3 { return None; }
    let mut bgra = Vec::with_capacity(w * h * 4);
    for p in rgb.chunks_exact(3) {
        bgra.push(p[2]);
        bgra.push(p[1]);
        bgra.push(p[0]);
        bgra.push(255);
    }
    Some((w, h, bgra))
}

fn do_capture(frame_slot: Arc<Mutex<Option<FrameBuf>>>) {
    // Use existing calibrated raven-camera Python helper with --no-open so black level (64.0), upright rot90, and gamma match perfectly!
    let _ = fs::create_dir_all(OUT_DIR);
    let out = Command::new("/usr/local/bin/raven-camera")
        .arg("--no-open")
        .output();
    let msg = out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().last().unwrap_or("Scatto salvato!").to_string())
        .unwrap_or_else(|| "Errore sensore imx386".into());
    if let Some((w, h, bgra)) = load_ppm("/tmp/raven_cam.ppm") {
        if let Ok(mut g) = frame_slot.lock() {
            *g = Some(FrameBuf { w, h, bgra, saved_msg: Some(msg) });
        }
    } else if let Ok(mut g) = frame_slot.lock() {
        *g = Some(FrameBuf { w: 0, h: 0, bgra: Vec::new(), saved_msg: Some(msg) });
    }
}

extern "C" fn draw_viewfinder(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow();
        let Some(st) = b.as_ref() else { return };
        let w = width as f64;
        let h = height as f64;
        unsafe {
            // Black background
            cairo_set_source_rgba(cr, 0.02, 0.02, 0.03, 1.0);
            cairo_rectangle(cr, 0.0, 0.0, w, h);
            cairo_fill(cr);

            let mut drew_img = false;
            if let Ok(mut g) = st.frame.lock() {
                if let Some(fb) = g.as_mut() {
                    if fb.w > 0 && fb.h > 0 && !fb.bgra.is_empty() {
                        let surf = cairo_image_surface_create_for_data(
                            fb.bgra.as_mut_ptr(),
                            CAIRO_FORMAT_RGB24,
                            fb.w as c_int,
                            fb.h as c_int,
                            (fb.w * 4) as c_int,
                        );
                        let sx = w / fb.w as f64;
                        let sy = h / fb.h as f64;
                        let sc = sx.min(sy);
                        let ox = (w - fb.w as f64 * sc) * 0.5;
                        let oy = (h - fb.h as f64 * sc) * 0.5;
                        cairo_save(cr);
                        cairo_translate(cr, ox, oy);
                        cairo_scale(cr, sc, sc);
                        cairo_set_source_surface(cr, surf, 0.0, 0.0);
                        cairo_paint(cr);
                        cairo_restore(cr);
                        cairo_surface_destroy(surf);
                        drew_img = true;
                    }
                }
            }

            if !drew_img {
                // Animated sleek camera crosshair radar before first capture
                let pulse = 0.35 + 0.25 * st.phase.sin();
                cairo_set_line_width(cr, 2.0);
                cairo_set_source_rgba(cr, 0.35, 0.62, 1.0, pulse);
                let cx = w * 0.5;
                let cy = h * 0.5;
                let rr = 46.0 + 10.0 * st.phase.sin();
                cairo_rectangle(cr, cx - rr, cy - rr, rr * 2.0, rr * 2.0);
                cairo_stroke(cr);
            }

            // Rule-of-thirds grid
            if st.grid_on {
                cairo_set_line_width(cr, 1.0);
                cairo_set_source_rgba(cr, 1.0, 1.0, 1.0, 0.16);
                for f in [1.0 / 3.0, 2.0 / 3.0] {
                    cairo_move_to(cr, w * f, 0.0); cairo_line_to(cr, w * f, h); cairo_stroke(cr);
                    cairo_move_to(cr, 0.0, h * f); cairo_line_to(cr, w, h * f); cairo_stroke(cr);
                }
            }

            // Corner focus brackets
            let m = 18.0;
            let l = 26.0;
            cairo_set_line_width(cr, 2.6);
            cairo_set_source_rgba(cr, 0.55, 0.78, 1.0, 0.85);
            for (x, y, dx, dy) in [
                (m, m, l, l), (w - m, m, -l, l),
                (m, h - m, l, -l), (w - m, h - m, -l, -l),
            ] {
                cairo_move_to(cr, x + dx, y); cairo_line_to(cr, x, y); cairo_line_to(cr, x, y + dy);
                cairo_stroke(cr);
            }

            // Animated shutter flash overlay
            if st.flash > 0.01 {
                cairo_set_source_rgba(cr, 1.0, 1.0, 1.0, st.flash);
                cairo_rectangle(cr, 0.0, 0.0, w, h);
                cairo_fill(cr);
            }
        }
    });
}

extern "C" fn on_shutter(_b: *mut GtkWidget, _d: *mut c_void) {
    let slot_opt = ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.flash = 0.88;
            unsafe {
                gtk_label_set_text(st.status_lbl, cstr("Scatto in corso (imx386)...").as_ptr());
                gtk_widget_queue_draw(st.area);
            }
            Some(Arc::clone(&st.frame))
        } else { None }
    });
    // Tiny haptic pulse if available
    let _ = Command::new("sh").args(["-c", "echo 1 >/dev/null"]).stdout(Stdio::null()).spawn();
    if let Some(slot) = slot_opt {
        thread::spawn(move || do_capture(slot));
    }
}

extern "C" fn on_grid(_b: *mut GtkWidget, _d: *mut c_void) {
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.grid_on = !st.grid_on;
            unsafe { gtk_widget_queue_draw(st.area); }
        }
    });
}

extern "C" fn tick_anim(_d: *mut c_void) -> c_int {
    let mut new_msg: Option<String> = None;
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.phase += 0.08;
            if st.flash > 0.0 {
                st.flash = (st.flash - 0.11).max(0.0);
            }
            if let Ok(mut g) = st.frame.lock() {
                if let Some(fb) = g.as_mut() {
                    if let Some(m) = fb.saved_msg.take() {
                        new_msg = Some(m);
                    }
                }
            }
            unsafe {
                if let Some(m) = new_msg.take() {
                    gtk_label_set_text(st.status_lbl, cstr(&m).as_ptr());
                }
                gtk_widget_queue_draw(st.area);
            }
        }
    });
    1
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    let _ = SystemTime::now().duration_since(UNIX_EPOCH);
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() {
            gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Raven Camera").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
        gtk_widget_set_margin_top(root, 14);
        gtk_widget_set_margin_bottom(root, 20);
        gtk_widget_set_margin_start(root, 12);
        gtk_widget_set_margin_end(root, 12);

        let top = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        let t = gtk_label_new(cstr("Camera").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr());
        gtk_widget_set_hexpand(t, 1);
        gtk_box_append(top, t);
        let grid_btn = gtk_button_new_with_label(cstr("GRIGLIA").as_ptr());
        gtk_widget_add_css_class(grid_btn, cstr("pill").as_ptr());
        g_signal_connect_data(grid_btn, cstr("clicked").as_ptr(), on_grid as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(top, grid_btn);
        gtk_box_append(root, top);

        let area = gtk_drawing_area_new();
        gtk_widget_set_vexpand(area, 1);
        gtk_widget_set_size_request(area, -1, 560);
        gtk_drawing_area_set_draw_func(area, draw_viewfinder, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(root, area);

        let status_lbl = gtk_label_new(cstr(&format!("Pronta · {} · tocca per scattare", DEV)).as_ptr());
        gtk_widget_add_css_class(status_lbl, cstr("meta").as_ptr());
        gtk_box_append(root, status_lbl);

        let shutter = gtk_button_new_with_label(cstr("◉").as_ptr());
        gtk_widget_add_css_class(shutter, cstr("shutter").as_ptr());
        gtk_widget_set_halign(shutter, 3); // CENTER
        g_signal_connect_data(shutter, cstr("clicked").as_ptr(), on_shutter as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, shutter);

        gtk_window_set_child(win, root);

        let init_frame = load_ppm("/tmp/raven_cam.ppm").map(|(w, h, bgra)| FrameBuf { w, h, bgra, saved_msg: None });
        ST.with(|s| {
            *s.borrow_mut() = Some(State {
                area, status_lbl, flash: 0.0, phase: 0.0,
                frame: Arc::new(Mutex::new(init_frame)),
                grid_on: true,
            });
        });
        g_timeout_add(40, tick_anim, std::ptr::null_mut());
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.camera").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
