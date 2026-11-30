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
    android_shown: bool,
}

thread_local! {
    static WL: RefCell<Wl> = RefCell::new(Wl::default());
}

fn program(app: &str) -> Option<&'static str> {
    APPS.iter().find(|(a, _, _)| *a == app).and_then(|(_, p, _)| p.iter().copied().find(|p| std::path::Path::new(p).exists()))
}

/// Android (Waydroid) is set up: its images are there
pub fn android_ready() -> bool {
    std::path::Path::new("/var/lib/waydroid/images/system.img").exists()
        || std::path::Path::new("/usr/share/waydroid-extra/images/system.img").exists()
        || std::path::Path::new("/etc/waydroid-extra/images/system.img").exists()
}

fn android_session() -> bool {
    std::fs::read_dir("/proc")
        .map(|rd| {
            rd.flatten().any(|e| {
                std::fs::read(e.path().join("cmdline"))
                    .map(|c| {
                        let c = String::from_utf8_lossy(&c);
                        c.contains("waydroid") && c.contains("session") && c.contains("start")
                    })
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Android up (container + session in our compositor), from any thread;
/// waits a little for a fresh start
pub fn ensure_android() {
    if android_session() {
        return;
    }
    let Some(socket) = SOCKET.lock().ok().and_then(|s| s.clone()) else { return };
    crate::system::helper(&["android", "start"]);
    let _ = std::process::Command::new("waydroid")
        .args(["session", "start"])
        .env("WAYLAND_DISPLAY", &socket)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    std::thread::sleep(std::time::Duration::from_secs(8));
}

static SOCKET: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Open a web page in the browser (Firefox): a new tab, or a new window
pub fn open_url(ui: &AppWindow, url: &str) {
    let Some(prog) = program("browser") else { return };
    let socket = WL.with(|w| w.borrow().handle.as_ref().map(|h| h.socket.clone()));
    let Some(socket) = socket else { return };
    let running = WL.with(|w| w.borrow().windows.contains_key("browser"));
    let _ = std::process::Command::new(prog)
        .args(if running { vec!["--new-tab", url] } else { vec![url] })
        .env("WAYLAND_DISPLAY", &socket)
        .env("MOZ_ENABLE_WAYLAND", "1")
        .env("GDK_BACKEND", "wayland")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    if !running {
        WL.with(|w| w.borrow_mut().pending = Some("browser".into()));
    }
    let g = ui.global::<Shell>();
    let w = ui.window().size().to_logical(ui.window().scale_factor());
    g.invoke_open_app("browser".into(), w.width / 2.0 - 28.0, 60.0, 56.0);
}

/// Start the Android container (root, through the helper) and the Waydroid
/// session in our compositor, then open `pkg`. Retries the launch until its
/// window shows up: the first start of Android takes a while
fn android_launch(socket: String, pkg: String) {
    std::thread::spawn(move || {
        ensure_android();
        for _ in 0..24 {
            let opened = WAITING.with_pending(|p| p.as_deref() != Some(pkg.as_str()));
            if opened {
                return;
            }
            let _ = std::process::Command::new("waydroid")
                .args(["app", "launch", &pkg])
                .env("WAYLAND_DISPLAY", &socket)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    });
}

/// The app being opened, readable from other threads (the launch retries)
struct Waiting(std::sync::Mutex<Option<String>>);
impl Waiting {
    fn set(&self, v: Option<String>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = v;
    }
    fn with_pending<T>(&self, f: impl FnOnce(&Option<String>) -> T) -> T {
        f(&self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}
static WAITING: Waiting = Waiting(std::sync::Mutex::new(None));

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
    if let (Some(h), Ok(mut s)) = (&h, SOCKET.lock()) {
        *s = Some(h.socket.clone());
    }
    WL.with(|w| w.borrow_mut().handle = h);
    let g = ui.global::<Shell>();
    g.on_wl_touch(|kind, slot, x, y| {
        send_shown(|id| ToWl::Touch { id, kind: kind as u8, slot, x: x as f64, y: y as f64 });
    });
    g.on_wl_back(|| {
        // Android: its own back key; a browser: Alt+Left
        let android = WL.with(|w| w.borrow().android_shown);
        send_shown(|_| if android { ToWl::Key(158) } else { ToWl::Chord(vec![56], 105) });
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
                let lower = app_id.to_lowercase();
                let app = APPS
                    .iter()
                    .find(|(_, _, a)| lower.contains(a))
                    .map(|(s, _, _)| s.to_string())
                    .or_else(|| lower.strip_prefix("waydroid.").map(|p| p.to_string()))
                    .or_else(|| w.pending.clone());
                if let Some(app) = app {
                    if !w.windows.contains_key(&app) {
                        w.windows.insert(app.clone(), id);
                    }
                    if w.pending.as_deref() == Some(app.as_str()) {
                        w.pending = None;
                        WAITING.set(None);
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
pub fn open(ui: &AppWindow, app: &str, android: bool) {
    let g = ui.global::<Shell>();
    let prog = if android && android_ready() { Some("waydroid") } else { program(app) };
    let Some(prog) = prog else {
        // a system app: the outside app (if one was shown) goes to the background
        hide(ui);
        g.set_wl_app(false);
        return;
    };
    g.set_wl_app(true);
    g.set_wl_has_frame(false);
    WL.with(|w| w.borrow_mut().android_shown = android);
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
            if android {
                WAITING.set(Some(app.to_string()));
                android_launch(socket, app.to_string());
                return;
            }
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

