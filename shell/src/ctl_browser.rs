//! Cheip Web, the shell side: the native bar, address field, tabs and menu
//! drive the page engine (system/cheip-web) over its socket, one JSON line
//! per command; the engine answers with its state after every change.
//! History for the address suggestions lives here.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Mutex;

use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{controller, AppWindow, WebG, WebTab};

static CONN: Mutex<Option<UnixStream>> = Mutex::new(None);
static CONNECTING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HISTORY: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
/// a command given before the engine was up (the first address typed)
static QUEUED: Mutex<Vec<Value>> = Mutex::new(Vec::new());

fn sock() -> String {
    format!("{}/cheip-web.sock", std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/run/user/0".into()))
}

fn history_file() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(std::path::PathBuf::from(home).join(".local/share/cheip-web/history.json"))
}

fn host_of(url: &str) -> String {
    let u = url.split("://").nth(1).unwrap_or(url);
    let h = u.split(['/', '?', '#']).next().unwrap_or("");
    h.strip_prefix("www.").unwrap_or(h).to_string()
}

fn send(v: Value) {
    let mut g = CONN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = g.as_mut() {
        let line = format!("{v}\n");
        if c.write_all(line.as_bytes()).is_ok() {
            return;
        }
        *g = None;
    }
    drop(g);
    QUEUED.lock().unwrap_or_else(|e| e.into_inner()).push(v);
    connect();
}

/// Connect to the engine (it may still be starting): retries for a minute
/// The browser is being opened: an engine started ahead of time loads its
/// page now (nothing happens for one that is already awake)
pub fn wake() {
    send(serde_json::json!({ "wake": 1 }));
}

pub fn connect() {
    if CONN.lock().map(|c| c.is_some()).unwrap_or(false) || CONNECTING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let t = std::time::Instant::now();
        let stream = loop {
            if let Ok(s) = UnixStream::connect(sock()) {
                break Some(s);
            }
            if t.elapsed() > std::time::Duration::from_secs(60) {
                break None;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        };
        CONNECTING.store(false, std::sync::atomic::Ordering::SeqCst);
        let Some(s) = stream else { return };
        let Ok(reader) = s.try_clone() else { return };
        {
            let mut w = s.try_clone().ok();
            if let Some(w) = w.as_mut() {
                for v in QUEUED.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
                    let _ = w.write_all(format!("{v}\n").as_bytes());
                }
            }
        }
        *CONN.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
        for line in BufReader::new(reader).lines() {
            let Ok(line) = line else { break };
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            if let Some(st) = v.get("state").cloned() {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = controller::ui_handle() {
                        apply(&ui, &st);
                    }
                });
            }
        }
        *CONN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    });
}

fn apply(ui: &AppWindow, st: &Value) {
    let g = ui.global::<WebG>();
    let s = |k: &str| st.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let b = |k: &str| st.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
    let url = s("url");
    let title = s("title");
    g.set_url(url.clone().into());
    g.set_host(host_of(&url).into());
    g.set_title(title.clone().into());
    g.set_progress(st.get("progress").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32);
    let loading = b("loading");
    g.set_loading(loading);
    g.set_can_back(b("can_back"));
    g.set_can_forward(b("can_forward"));
    g.set_secure(b("secure") || url.is_empty());
    g.set_lite(b("lite"));
    g.set_cur(st.get("cur").and_then(|v| v.as_i64()).unwrap_or(0) as i32);
    let tabs: Vec<WebTab> = st
        .get("tabs")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .map(|t| {
                    let u = t.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let ti = t.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    WebTab { title: if ti.is_empty() { host_of(&u).into() } else { ti.into() }, host: host_of(&u).into(), url: u.into() }
                })
                .collect()
        })
        .unwrap_or_default();
    g.set_tabs(ModelRc::new(VecModel::from(tabs)));
    // history: a page that finished loading
    if !loading && url.starts_with("http") {
        let mut h = HISTORY.lock().unwrap_or_else(|e| e.into_inner());
        h.retain(|(u, _)| *u != url);
        h.insert(0, (url, if title.is_empty() { String::new() } else { title }));
        h.truncate(300);
        if let Some(p) = history_file() {
            let _ = std::fs::create_dir_all(p.parent().unwrap_or(std::path::Path::new("/")));
            let _ = std::fs::write(p, serde_json::to_string(&*h).unwrap_or_default());
        }
    }
}

fn suggest(ui: &AppWindow, q: &str) {
    let q = q.trim().to_lowercase();
    let mut v: Vec<WebTab> = Vec::new();
    if !q.is_empty() {
        // first: what was typed, as a search or an address
        v.push(WebTab { title: q.clone().into(), host: if q.contains('.') && !q.contains(' ') { "Go to address".into() } else { "Search".into() }, url: "".into() });
    }
    let h = HISTORY.lock().unwrap_or_else(|e| e.into_inner());
    for (u, t) in h.iter() {
        if v.len() >= 8 {
            break;
        }
        if q.is_empty() || u.to_lowercase().contains(&q) || t.to_lowercase().contains(&q) {
            v.push(WebTab { title: if t.is_empty() { host_of(u).into() } else { t.clone().into() }, host: host_of(u).into(), url: u.clone().into() });
        }
    }
    ui.global::<WebG>().set_suggestions(ModelRc::new(VecModel::from(v)));
}

/// Forget every visited page
pub fn clear_history() {
    HISTORY.lock().unwrap_or_else(|e| e.into_inner()).clear();
    if let Some(p) = history_file() {
        let _ = std::fs::remove_file(p);
    }
}

pub fn wire(ui: &AppWindow) {
    if let Some(p) = history_file() {
        if let Ok(t) = std::fs::read_to_string(p) {
            if let Ok(h) = serde_json::from_str::<Vec<(String, String)>>(&t) {
                *HISTORY.lock().unwrap_or_else(|e| e.into_inner()) = h;
            }
        }
    }
    let g = ui.global::<WebG>();
    g.on_go(|t| send(json!({ "go": t.as_str() })));
    g.on_back(|| send(json!({ "back": 1 })));
    g.on_forward(|| send(json!({ "forward": 1 })));
    g.on_reload(|| send(json!({ "reload": 1 })));
    g.on_stop(|| send(json!({ "stop": 1 })));
    g.on_new_tab(|| {
        send(json!({ "new_tab": "" }));
        if let Some(ui) = controller::ui_handle() {
            ui.global::<WebG>().set_editing(true);
        }
    });
    g.on_select(|i| send(json!({ "select": i })));
    g.on_close(|i| send(json!({ "close": i })));
    g.on_set_lite(|on| {
        send(json!({ "lite": on }));
        if let Some(ui) = controller::ui_handle() {
            ui.global::<WebG>().set_lite(on);
            controller::toast(&ui, if on { "Lite on: no ads, no trackers" } else { "Lite off: full pages, slower" });
        }
    });
    g.on_typed(|t| {
        if let Some(ui) = controller::ui_handle() {
            suggest(&ui, t.as_str());
        }
    });
    g.on_copy_link(|| send(json!({ "go": "" })));
}
