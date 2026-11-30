//! Outside apps in the shell: the compositor thread (wl.rs) on one side, the
//! app window on the other. For now one app: the browser (Firefox), opened in
//! place of the built-in reader when it is installed. Android through
//! Waydroid comes in the same way next.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};

use crate::wl::{self, ToUi, ToWl};
use crate::{AppWindow, Shell};

/// App id in the shell -> program and the Wayland app_id it shows up with
const APPS: &[(&str, &[&str], &str)] = &[
    ("browser", &["/usr/bin/firefox-esr", "/usr/bin/firefox"], "firefox"),
];

#[derive(Default)]
struct Wl {
    handle: Option<wl::Handle>,
    /// shell app id -> compositor window id
    windows: HashMap<String, u32>,
    /// launched, window not there yet
    pending: Option<String>,
    shown: Option<u32>,
}

thread_local! {
    static WL: RefCell<Wl> = RefCell::new(Wl::default());
}

fn program(app: &str) -> Option<&'static str> {
    APPS.iter().find(|(a, _, _)| *a == app).and_then(|(_, p, _)| p.iter().copied().find(|p| std::path::Path::new(p).exists()))
}

/// This shell app runs as an outside app on this phone
pub fn is_wl_app(app: &str) -> bool {
    program(app).is_some()
}

pub fn start(ui: &AppWindow) {
    let weak = ui.as_weak();
    let h = wl::start(move |ev| {
        let weak = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                on_event(&ui, ev);
            }
        });
    });
    match &h {
        Some(h) => eprintln!("wayland: apps connect to {}", h.socket),
        None => eprintln!("wayland: compositor not started"),
    }
    WL.with(|w| w.borrow_mut().handle = h);
    let g = ui.global::<Shell>();
    g.on_wl_touch(|kind, slot, x, y| {
        send_shown(|id| ToWl::Touch { id, kind: kind as u8, slot, x: x as f64, y: y as f64 });
    });
    g.on_wl_size(|w, h| {
        send(ToWl::Size { w: w.round() as i32, h: h.round() as i32 });
    });
}

fn send(m: ToWl) {
    WL.with(|w| {
        if let Some(h) = &w.borrow().handle {
            let _ = h.tx.send(m);
        }
    });
}

fn send_shown(f: impl FnOnce(u32) -> ToWl) {
    let id = WL.with(|w| w.borrow().shown);
    if let Some(id) = id {
        send(f(id));
    }
}

fn on_event(ui: &AppWindow, ev: ToUi) {
    let g = ui.global::<Shell>();
    match ev {
        ToUi::Opened { id, app_id, .. } => {
            let mut show = false;
            WL.with(|w| {
                let mut w = w.borrow_mut();
                // which shell app this window belongs to
                let app = APPS
                    .iter()
                    .find(|(_, _, a)| app_id.to_lowercase().contains(a))
                    .map(|(s, _, _)| s.to_string())
                    .or_else(|| w.pending.clone());
                if let Some(app) = app {
                    if !w.windows.contains_key(&app) {
                        w.windows.insert(app.clone(), id);
                    }
                    if w.pending.as_deref() == Some(app.as_str()) {
                        w.pending = None;
                    }
                    if g.get_app_open() && g.get_app_id().as_str() == app {
                        w.shown = Some(id);
                        show = true;
                    }
                }
            });
            if show {
                send(ToWl::Show(Some(id)));
            }
        }
        ToUi::Title { .. } => {}
        ToUi::Frame { id, w, h, rgba } => {
            let shown = WL.with(|x| x.borrow().shown);
            if shown == Some(id) && g.get_app_open() {
                let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, w, h);
                g.set_wl_frame(Image::from_rgba8_premultiplied(buf));
                g.set_wl_has_frame(true);
            }
            WL.with(|x| {
                if let Some(h) = &x.borrow().handle {
                    h.taken.store(true, Ordering::Release);
                }
            });
        }
        ToUi::Closed { id } => {
            let mut was_shown = false;
            WL.with(|w| {
                let mut w = w.borrow_mut();
                w.windows.retain(|_, v| *v != id);
                if w.shown == Some(id) {
                    w.shown = None;
                    was_shown = true;
                }
            });
            if was_shown {
                g.set_wl_has_frame(false);
                if g.get_app_open() {
                    g.invoke_close_app();
                }
            }
        }
    }
}

/// The shell opens `app`: show its window, start it if it isn't running
pub fn open(ui: &AppWindow, app: &str) {
    let g = ui.global::<Shell>();
    let Some(prog) = program(app) else {
        // a system app: the outside app (if one was shown) goes to the background
        hide(ui);
        g.set_wl_app(false);
        return;
    };
    g.set_wl_app(true);
    g.set_wl_has_frame(false);
    g.set_wl_kb(false);
    let (win, socket) = WL.with(|w| {
        let w = w.borrow();
        (w.windows.get(app).copied(), w.handle.as_ref().map(|h| h.socket.clone()))
    });
    let Some(socket) = socket else { return };
    match win {
        Some(id) => {
            WL.with(|w| w.borrow_mut().shown = Some(id));
            send(ToWl::Show(Some(id)));
        }
        None => {
            WL.with(|w| {
                let mut w = w.borrow_mut();
                w.shown = None;
                w.pending = Some(app.to_string());
            });
            send(ToWl::Show(None));
            let mut c = std::process::Command::new(prog);
            c.env("WAYLAND_DISPLAY", &socket)
                .env("XDG_SESSION_TYPE", "wayland")
                .env("GDK_BACKEND", "wayland")
                .env("MOZ_ENABLE_WAYLAND", "1")
                // no GPU buffers yet: Firefox and GTK draw on the CPU
                .env("GSK_RENDERER", "cairo")
                .env("LIBGL_ALWAYS_SOFTWARE", "1")
                .env("MOZ_WEBRENDER", "1")
                .env_remove("DISPLAY")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());
            if let Err(e) = c.spawn() {
                eprintln!("wayland: {prog}: {e}");
            }
        }
    }
}

/// The app window closed or went to the background
pub fn hide(ui: &AppWindow) {
    let g = ui.global::<Shell>();
    if !g.get_wl_app() {
        return;
    }
    WL.with(|w| w.borrow_mut().shown = None);
    send(ToWl::Show(None));
    g.set_wl_kb(false);
}

/// Keyboard keys for the outside app; true if taken
pub fn key(ui: &AppWindow, t: &str) -> bool {
    let g = ui.global::<Shell>();
    if !(g.get_wl_app() && g.get_app_open() && g.get_wl_kb()) {
        return false;
    }
    use slint::platform::Key;
    let code = |k: Key| -> String { slint::SharedString::from(k).to_string() };
    let m = if t == code(Key::Backspace) {
        ToWl::Key(14)
    } else if t == "\n" || t == "\r" || t == code(Key::Return) {
        ToWl::Key(28)
    } else if t == code(Key::LeftArrow) {
        ToWl::Key(105)
    } else if t == code(Key::RightArrow) {
        ToWl::Key(106)
    } else if t == code(Key::UpArrow) {
        ToWl::Key(103)
    } else if t == code(Key::DownArrow) {
        ToWl::Key(108)
    } else {
        ToWl::Text(t.to_string())
    };
    send(m);
    true
}

