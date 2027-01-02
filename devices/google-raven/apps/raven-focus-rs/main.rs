// Raven Focus Native — Dot Shell x Android 17 Minimalist Pomodoro / Focus Timer
// Animated Cairo progress ring, signal dot, popup banner + stereo chime at completion

use std::cell::RefCell;
use std::f64::consts::PI;
use std::ffi::CString;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::process::Command;

const CSS: &str = r#"
window { background-color: #000000; color: #f4f5f7; font-family: "DejaVu Sans", sans-serif; }
.title { font-size: 28px; font-weight: 700; color: #f8f9fb; letter-spacing: -0.6px; }
.sub { font-size: 10px; font-weight: 700; color: #8b909d; letter-spacing: 1.4px; }
.clock { font-size: 46px; font-weight: 700; color: #f8f9fb; letter-spacing: 1.5px; }
button.chip {
    background-image: none; background-color: #191c24; border: none; border-radius: 999px;
    color: #d6dae3; font-size: 12px; font-weight: 700; letter-spacing: 0.7px; padding: 10px 14px; box-shadow: none;
}
button.chip:active { background-color: #f4f5f7; color: #000000; }
button.primary {
    background-image: none; background-color: #f4f5f7; border: none; border-radius: 999px;
    color: #000000; font-size: 15px; font-weight: 700; letter-spacing: 0.6px; padding: 16px 34px; box-shadow: none;
}
button.primary.running { background-color: #ff3b30; color: #ffffff; }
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
    fn gtk_label_set_xalign(l: *mut GtkWidget, x: f32);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_button_set_label(b: *mut GtkWidget, s: *const c_char);
    fn gtk_drawing_area_new() -> *mut GtkWidget;
    fn gtk_drawing_area_set_draw_func(a: *mut GtkWidget, f: extern "C" fn(*mut GtkWidget, *mut CairoT, c_int, c_int, *mut c_void), d: *mut c_void, dr: *const c_void);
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
    fn cairo_arc(cr: *mut CairoT, xc: c_double, yc: c_double, r: c_double, a1: c_double, a2: c_double);
    fn cairo_stroke(cr: *mut CairoT);
    fn cairo_fill(cr: *mut CairoT);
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
    total_s: f64,
    rem_s: f64,
    running: bool,
    pulse: f64,
    area: *mut GtkWidget,
    clock_lbl: *mut GtkWidget,
    sub_lbl: *mut GtkWidget,
    go_btn: *mut GtkWidget,
}
thread_local! { static ST: RefCell<Option<State>> = const { RefCell::new(None) }; }

extern "C" fn draw_ring(_w: *mut GtkWidget, cr: *mut CairoT, width: c_int, height: c_int, _d: *mut c_void) {
    ST.with(|s| {
        let b = s.borrow(); let Some(st) = b.as_ref() else { return };
        let cx = width as f64 * 0.5; let cy = height as f64 * 0.5;
        let r = (width.min(height) as f64) * 0.36;
        let frac = if st.total_s > 0.0 { (st.rem_s / st.total_s).clamp(0.0, 1.0) } else { 0.0 };
        unsafe {
            cairo_set_line_cap(cr, 1);
            // Dot matrix ring track
            for i in 0..60 {
                let ang = -PI * 0.5 + (i as f64 / 60.0) * 2.0 * PI;
                let dx = cx + ang.cos() * (r + 18.0);
                let dy = cy + ang.sin() * (r + 18.0);
                let active = (i as f64 / 60.0) <= frac;
                if active { cairo_set_source_rgba(cr, 0.96, 0.97, 0.98, 0.75); }
                else { cairo_set_source_rgba(cr, 0.25, 0.27, 0.32, 0.45); }
                cairo_arc(cr, dx, dy, if i % 5 == 0 { 3.0 } else { 1.6 }, 0.0, 2.0 * PI);
                cairo_fill(cr);
            }
            // Main track
            cairo_set_line_width(cr, 10.0);
            cairo_set_source_rgba(cr, 0.12, 0.13, 0.17, 1.0);
            cairo_arc(cr, cx, cy, r, 0.0, 2.0 * PI);
            cairo_stroke(cr);
            // Progress arc
            if st.running { cairo_set_source_rgba(cr, 1.0, 0.23, 0.19, 1.0); }
            else { cairo_set_source_rgba(cr, 0.96, 0.97, 0.98, 1.0); }
            cairo_arc(cr, cx, cy, r, -PI * 0.5, -PI * 0.5 + 2.0 * PI * frac);
            cairo_stroke(cr);
            // Leading signal dot
            let end_a = -PI * 0.5 + 2.0 * PI * frac;
            let ex = cx + end_a.cos() * r;
            let ey = cy + end_a.sin() * r;
            let dr = if st.running { 7.0 + 2.0 * st.pulse.sin() } else { 6.0 };
            cairo_set_source_rgba(cr, 1.0, 1.0, 1.0, 1.0);
            cairo_arc(cr, ex, ey, dr, 0.0, 2.0 * PI);
            cairo_fill(cr);
        }
    });
}

fn fmt_time(s: f64) -> String {
    let sec = s.ceil() as u64;
    format!("{:02}:{:02}", sec / 60, sec % 60)
}

extern "C" fn on_preset(_b: *mut GtkWidget, data: *mut c_void) {
    let secs = data as usize as f64;
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.total_s = secs; st.rem_s = secs; st.running = false;
            unsafe {
                gtk_label_set_text(st.clock_lbl, cstr(&fmt_time(st.rem_s)).as_ptr());
                gtk_button_set_label(st.go_btn, cstr("START").as_ptr());
                gtk_widget_remove_css_class(st.go_btn, cstr("running").as_ptr());
                gtk_label_set_text(st.sub_lbl, cstr("●  PRONTO").as_ptr());
                gtk_widget_queue_draw(st.area);
            }
        }
    });
}

extern "C" fn on_toggle(_b: *mut GtkWidget, _d: *mut c_void) {
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.running = !st.running;
            unsafe {
                if st.running {
                    gtk_button_set_label(st.go_btn, cstr("PAUSA").as_ptr());
                    gtk_widget_add_css_class(st.go_btn, cstr("running").as_ptr());
                    gtk_label_set_text(st.sub_lbl, cstr("●  FOCUS ATTIVO").as_ptr());
                } else {
                    gtk_button_set_label(st.go_btn, cstr("START").as_ptr());
                    gtk_widget_remove_css_class(st.go_btn, cstr("running").as_ptr());
                    gtk_label_set_text(st.sub_lbl, cstr("●  IN PAUSA").as_ptr());
                }
            }
        }
    });
}

extern "C" fn tick(_d: *mut c_void) -> c_int {
    let mut finished = false;
    ST.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            st.pulse += 0.16;
            if st.running {
                st.rem_s = (st.rem_s - 0.05).max(0.0);
                unsafe { gtk_label_set_text(st.clock_lbl, cstr(&fmt_time(st.rem_s)).as_ptr()); }
                if st.rem_s <= 0.0 {
                    st.running = false; finished = true;
                    unsafe {
                        gtk_button_set_label(st.go_btn, cstr("START").as_ptr());
                        gtk_widget_remove_css_class(st.go_btn, cstr("running").as_ptr());
                        gtk_label_set_text(st.sub_lbl, cstr("●  COMPLETATO").as_ptr());
                    }
                }
            }
            unsafe { gtk_widget_queue_draw(st.area); }
        }
    });
    if finished {
        let _ = Command::new("sh").args(["-c", "printf 'linux.desktop.raven-focus|Focus|Sessione completata!\\n' > /run/cheip-notify.fifo; killall aplay 2>/dev/null || true; /usr/local/bin/raven-audio-setup >/dev/null 2>&1 || true; aplay -q -D plughw:0,5 /tmp/notif_chime.wav 2>/dev/null &"]).spawn();
    }
    1
}

extern "C" fn on_activate(app: *mut GtkWidget, _d: *mut c_void) {
    unsafe {
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_string(css, cstr(CSS).as_ptr());
        let d = gdk_display_get_default();
        if !d.is_null() { gtk_style_context_add_provider_for_display(d, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION); }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Focus").as_ptr());
        gtk_window_set_decorated(win, 0); gtk_window_maximize(win); gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 16);
        gtk_widget_set_margin_top(root, 20); gtk_widget_set_margin_bottom(root, 28);
        gtk_widget_set_margin_start(root, 18); gtk_widget_set_margin_end(root, 18);

        let t = gtk_label_new(cstr("Focus").as_ptr());
        gtk_widget_add_css_class(t, cstr("title").as_ptr()); gtk_label_set_xalign(t, 0.0);
        let sub_lbl = gtk_label_new(cstr("●  PRONTO  ·  DOT TIMER").as_ptr());
        gtk_widget_add_css_class(sub_lbl, cstr("sub").as_ptr()); gtk_label_set_xalign(sub_lbl, 0.0);
        gtk_box_append(root, t); gtk_box_append(root, sub_lbl);

        let area = gtk_drawing_area_new();
        gtk_widget_set_size_request(area, -1, 320);
        gtk_widget_set_vexpand(area, 1);
        gtk_drawing_area_set_draw_func(area, draw_ring, std::ptr::null_mut(), std::ptr::null());
        gtk_box_append(root, area);

        let clock_lbl = gtk_label_new(cstr("25:00").as_ptr());
        gtk_widget_add_css_class(clock_lbl, cstr("clock").as_ptr());
        gtk_box_append(root, clock_lbl);

        let presets = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_box_set_homogeneous(presets, 1);
        for (secs, lbl) in [(10usize, "10S"), (300, "5M"), (900, "15M"), (1500, "25M")] {
            let b = gtk_button_new_with_label(cstr(lbl).as_ptr());
            gtk_widget_add_css_class(b, cstr("chip").as_ptr());
            g_signal_connect_data(b, cstr("clicked").as_ptr(), on_preset as *const c_void, secs as *mut c_void, std::ptr::null(), 0);
            gtk_box_append(presets, b);
        }
        gtk_box_append(root, presets);

        let go_btn = gtk_button_new_with_label(cstr("START").as_ptr());
        gtk_widget_add_css_class(go_btn, cstr("primary").as_ptr());
        g_signal_connect_data(go_btn, cstr("clicked").as_ptr(), on_toggle as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        gtk_box_append(root, go_btn);

        gtk_window_set_child(win, root);
        ST.with(|s| { *s.borrow_mut() = Some(State { total_s: 1500.0, rem_s: 1500.0, running: false, pulse: 0.0, area, clock_lbl, sub_lbl, go_btn }); });
        g_timeout_add(50, tick, std::ptr::null_mut());
        gtk_window_present(win);
    }
}

fn main() {
    unsafe {
        let app = gtk_application_new(cstr("os.cheip.raven.focus").as_ptr(), 0);
        g_signal_connect_data(app, cstr("activate").as_ptr(), on_activate as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
