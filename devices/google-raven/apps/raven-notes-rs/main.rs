// Raven Notes Native — Zero-dependency pure Rust GTK4/Wayland AMOLED Smart Notes
// Powered 100% offline by Qwen2.5-3B-Instruct Q4_K_M (fallback 1.5B) via llama-cli -st

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::fs;
use std::io::Read;
use std::os::raw::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const NOTES_FILE: &str = "/root/raven_notes.json";
const MODEL_3B: &str = "/root/models/qwen2.5-3b-instruct-q4_k_m.gguf";
const MODEL_15B: &str = "/root/models/qwen2.5-1.5b-instruct-q4_k_m.gguf";
const LLAMA_CLI: &str = "/usr/bin/llama-cli";
const NOTIFY_FIFO: &str = "/run/cheip-notify.fifo";

const CSS: &str = r#"
window {
    background-color: #000000;
    color: #f4f5f7;
    font-family: "DejaVu Sans", sans-serif;
}
.header-title {
    font-size: 28px;
    font-weight: 700;
    color: #f8f9fb;
    letter-spacing: -0.6px;
}
.header-sub {
    font-size: 10px;
    font-weight: 700;
    color: #8b909d;
    letter-spacing: 1.4px;
}
.card {
    background-color: #101218;
    border: none;
    border-radius: 30px;
    padding: 18px;
}
.composer-view {
    background-color: #101218;
    color: #f4f5f7;
    font-size: 15px;
}
.composer-view text {
    background-color: #101218;
    color: #f4f5f7;
}
button.chip {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #d6dae3;
    padding: 9px 16px;
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.4px;
    box-shadow: none;
}
button.chip:active {
    background-color: #f4f5f7;
    color: #000000;
}
button.primary {
    background-image: none;
    background-color: #f4f5f7;
    border: none;
    border-radius: 999px;
    color: #000000;
    font-size: 14px;
    font-weight: 700;
    letter-spacing: 0.3px;
    padding: 15px 22px;
    box-shadow: none;
    transition: all 140ms ease;
}
button.primary:active {
    background-color: #cfd5e2;
}
button.primary:disabled {
    background-color: #2a2e39;
    color: #6f7585;
}
button.mini {
    background-image: none;
    background-color: #191c24;
    border: none;
    border-radius: 999px;
    color: #d6dae3;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.5px;
    padding: 8px 15px;
    box-shadow: none;
}
button.danger {
    color: #ff6b6b;
}
.status {
    font-size: 11px;
    font-weight: 600;
    color: #9aa0ad;
    letter-spacing: 0.3px;
}
.badge {
    font-size: 10px;
    font-weight: 700;
    padding: 4px 10px;
    border-radius: 999px;
    letter-spacing: 0.9px;
}
.cat-spesa { background-color: #1a2420; color: #b7f2d0; }
.cat-todo { background-color: #1c202c; color: #c9d8ff; }
.cat-promemoria { background-color: #272017; color: #ffe0a3; }
.cat-riassunto { background-color: #201c28; color: #dfd0ff; }
.note-title {
    font-size: 17px;
    font-weight: 700;
    color: #f8f9fb;
}
.note-summary {
    font-size: 13px;
    color: #9aa0ad;
}
.note-meta {
    font-size: 10px;
    font-weight: 600;
    color: #6e7482;
    letter-spacing: 0.6px;
}
checkbutton {
    color: #eceef2;
    font-size: 14px;
    padding: 6px 2px;
}
checkbutton.done label {
    color: #5c616e;
    text-decoration-line: line-through;
}
.empty {
    color: #5c616e;
    font-size: 13px;
    padding: 28px 16px;
}
"#;

const SYSTEM_PROMPT: &str = "Sei Raven Notes. Riordina le parole dell'utente.\n\
Rispondi SOLO con un JSON valido (nessun testo extra, niente markdown):\n\
{\"category\":\"spesa\",\"title\":\"Lista della spesa\",\"summary\":\"Breve frase\",\"items\":[\"Latte\",\"Uova\"]}\n\
Valori possibili per category: spesa, todo, promemoria, riassunto.\n\
items deve essere un array di stringhe brevi con l'iniziale maiuscola.";

// Minimal GTK4 / GLib / GObject / Gio C bindings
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
const GTK_ALIGN_START: c_int = 1;
const GTK_POLICY_NEVER: c_int = 2;
const GTK_POLICY_AUTOMATIC: c_int = 1;

#[link(name = "gtk-4")]
extern "C" {
    fn gtk_application_new(application_id: *const c_char, flags: c_int) -> *mut GApplication;
    fn gtk_application_window_new(app: *mut GApplication) -> *mut GtkWidget;
    fn gtk_window_set_title(window: *mut GtkWidget, title: *const c_char);
    fn gtk_window_set_default_size(window: *mut GtkWidget, width: c_int, height: c_int);
    fn gtk_window_set_decorated(window: *mut GtkWidget, setting: c_int);
    fn gtk_window_maximize(window: *mut GtkWidget);
    fn gtk_window_set_child(window: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_window_present(window: *mut GtkWidget);

    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_box_append(box_: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_box_remove(box_: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_widget_get_first_child(widget: *mut GtkWidget) -> *mut GtkWidget;

    fn gtk_scrolled_window_new() -> *mut GtkWidget;
    fn gtk_scrolled_window_set_child(sw: *mut GtkWidget, child: *mut GtkWidget);
    fn gtk_scrolled_window_set_policy(sw: *mut GtkWidget, h: c_int, v: c_int);
    fn gtk_widget_set_vexpand(widget: *mut GtkWidget, expand: c_int);
    fn gtk_widget_set_hexpand(widget: *mut GtkWidget, expand: c_int);
    fn gtk_widget_set_halign(widget: *mut GtkWidget, align: c_int);
    fn gtk_widget_set_size_request(widget: *mut GtkWidget, w: c_int, h: c_int);
    fn gtk_widget_set_margin_top(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_bottom(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_start(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_set_margin_end(widget: *mut GtkWidget, margin: c_int);
    fn gtk_widget_add_css_class(widget: *mut GtkWidget, css_class: *const c_char);
    fn gtk_widget_remove_css_class(widget: *mut GtkWidget, css_class: *const c_char);
    fn gtk_widget_set_sensitive(widget: *mut GtkWidget, sensitive: c_int);

    fn gtk_label_new(str_: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(label: *mut GtkWidget, str_: *const c_char);
    fn gtk_label_set_wrap(label: *mut GtkWidget, wrap: c_int);
    fn gtk_label_set_xalign(label: *mut GtkWidget, xalign: f32);

    fn gtk_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_check_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    fn gtk_check_button_get_active(cb: *mut GtkWidget) -> c_int;
    fn gtk_check_button_set_active(cb: *mut GtkWidget, setting: c_int);

    fn gtk_text_view_new() -> *mut GtkWidget;
    fn gtk_text_view_set_wrap_mode(tv: *mut GtkWidget, mode: c_int);
    fn gtk_text_view_get_buffer(tv: *mut GtkWidget) -> *mut GtkTextBuffer;
    fn gtk_text_buffer_set_text(buf: *mut GtkTextBuffer, text: *const c_char, len: c_int);
    fn gtk_text_buffer_get_start_iter(buf: *mut GtkTextBuffer, iter: *mut [u8; 80]);
    fn gtk_text_buffer_get_end_iter(buf: *mut GtkTextBuffer, iter: *mut [u8; 80]);
    fn gtk_text_buffer_get_text(
        buf: *mut GtkTextBuffer,
        start: *const [u8; 80],
        end: *const [u8; 80],
        include_hidden: c_int,
    ) -> *mut c_char;

    fn gtk_css_provider_new() -> *mut GtkCssProvider;
    fn gtk_css_provider_load_from_string(provider: *mut GtkCssProvider, string: *const c_char);
    fn gdk_display_get_default() -> *mut GdkDisplay;
    fn gtk_style_context_add_provider_for_display(
        display: *mut GdkDisplay,
        provider: *mut GtkStyleProvider,
        priority: c_uint,
    );
}

#[link(name = "gio-2.0")]
extern "C" {
    fn g_application_run(app: *mut GApplication, argc: c_int, argv: *mut *mut c_char) -> c_int;
}

#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(
        instance: *mut GObject,
        detailed_signal: *const c_char,
        c_handler: *const c_void,
        data: *mut c_void,
        destroy_data: *const c_void,
        connect_flags: c_int,
    ) -> c_ulong;
    fn g_object_unref(object: *mut c_void);
}

#[link(name = "glib-2.0")]
extern "C" {
    fn g_free(mem: *mut c_void);
    fn g_timeout_add(
        interval: c_uint,
        function: extern "C" fn(*mut c_void) -> c_int,
        data: *mut c_void,
    ) -> c_uint;
}

#[link(name = "c")]
extern "C" {
    fn openpty(
        amaster: *mut c_int,
        aslave: *mut c_int,
        name: *mut c_char,
        termp: *const c_void,
        winp: *const c_void,
    ) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn fork() -> c_int;
    fn dup2(oldfd: c_int, newfd: c_int) -> c_int;
    fn setsid() -> c_int;
    fn execv(path: *const c_char, argv: *const *const c_char) -> c_int;
    fn _exit(status: c_int) -> !;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn kill(pid: c_int, sig: c_int) -> c_int;
}

fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}

fn connect_signal(obj: *mut GtkWidget, sig: &str, cb: extern "C" fn(*mut GtkWidget, *mut c_void), data: *mut c_void) {
    let s = cstr(sig);
    unsafe {
        g_signal_connect_data(obj, s.as_ptr(), cb as *const c_void, data, std::ptr::null(), 0);
    }
}

#[derive(Clone, Debug)]
struct NoteItem {
    text: String,
    done: bool,
}

#[derive(Clone, Debug)]
struct Note {
    id: u64,
    category: String,
    title: String,
    summary: String,
    items: Vec<NoteItem>,
    elapsed: f64,
    created_at: String,
}

// Tiny JSON string escaper / parser
fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_json_str(src: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let idx = src.find(&pat)?;
    let rest = &src[idx + pat.len()..];
    let colon = rest.find(':')?;
    let mut chars = rest[colon + 1..].trim_start().chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut esc = false;
    for ch in chars {
        if esc {
            out.push(match ch {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_num(src: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let idx = src.find(&pat)?;
    let rest = &src[idx + pat.len()..];
    let colon = rest.find(':')?;
    let num_str: String = rest[colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    num_str.parse().ok()
}

fn extract_json_bool(src: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let idx = src.find(&pat)?;
    let rest = &src[idx + pat.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    if val.starts_with("true") {
        Some(true)
    } else if val.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_items_array(src: &str) -> Vec<NoteItem> {
    let mut items = Vec::new();
    let Some(idx) = src.find("\"items\"") else { return items };
    let rest = &src[idx + 7..];
    let Some(open) = rest.find('[') else { return items };
    let arr = &rest[open + 1..];
    let mut depth = 0i32;
    let mut end = arr.len();
    for (i, ch) in arr.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' if depth == 0 => { end = i; break; }
            ']' => depth -= 1,
            _ => {}
        }
    }
    let inner = &arr[..end];
    if inner.trim_start().starts_with('{') {
        // Array of objects {"text": "...", "done": false}
        let mut cur = inner;
        while let Some(o) = cur.find('{') {
            let sub = &cur[o..];
            let Some(c) = sub.find('}') else { break };
            let obj = &sub[..c + 1];
            let text = extract_json_str(obj, "text")
                .or_else(|| extract_json_str(obj, "name"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let done = extract_json_bool(obj, "done").unwrap_or(false);
            if !text.is_empty() {
                items.push(NoteItem { text, done });
            }
            cur = &sub[c + 1..];
        }
    } else {
        // Array of strings ["Latte", "Uova"]
        let mut in_str = false;
        let mut esc = false;
        let mut buf = String::new();
        for ch in inner.chars() {
            if !in_str {
                if ch == '"' {
                    in_str = true;
                    buf.clear();
                }
            } else if esc {
                buf.push(ch);
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
                let t = buf.trim().trim_start_matches(['-', '*', ' ']).to_string();
                if !t.is_empty() {
                    items.push(NoteItem { text: t, done: false });
                }
            } else {
                buf.push(ch);
            }
        }
    }
    items
}

fn load_notes() -> Vec<Note> {
    let Ok(raw) = fs::read_to_string(NOTES_FILE) else { return Vec::new() };
    let mut notes = Vec::new();
    let mut i = 0usize;
    let bytes = raw.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i;
            let mut depth = 0i32;
            let mut in_str = false;
            let mut esc = false;
            while i < bytes.len() {
                let ch = bytes[i];
                if in_str {
                    if esc { esc = false; }
                    else if ch == b'\\' { esc = true; }
                    else if ch == b'"' { in_str = false; }
                } else {
                    if ch == b'"' { in_str = true; }
                    else if ch == b'{' { depth += 1; }
                    else if ch == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            let obj = &raw[start..=i];
                            if let Some(title) = extract_json_str(obj, "title") {
                                notes.push(Note {
                                    id: extract_json_num(obj, "id").unwrap_or(0.0) as u64,
                                    category: extract_json_str(obj, "category").unwrap_or_else(|| "riassunto".into()),
                                    title,
                                    summary: extract_json_str(obj, "summary").unwrap_or_default(),
                                    items: extract_items_array(obj),
                                    elapsed: extract_json_num(obj, "elapsed").unwrap_or(0.0),
                                    created_at: extract_json_str(obj, "created_at").unwrap_or_default(),
                                });
                            }
                            break;
                        }
                    }
                }
                i += 1;
            }
        }
        i += 1;
    }
    notes
}

fn save_notes(notes: &[Note]) {
    let mut out = String::from("[\n");
    for (ni, n) in notes.iter().enumerate() {
        out.push_str("  {\n");
        out.push_str(&format!("    \"id\": {},\n", n.id));
        out.push_str(&format!("    \"category\": \"{}\",\n", json_esc(&n.category)));
        out.push_str(&format!("    \"title\": \"{}\",\n", json_esc(&n.title)));
        out.push_str(&format!("    \"summary\": \"{}\",\n", json_esc(&n.summary)));
        out.push_str("    \"items\": [\n");
        for (ii, it) in n.items.iter().enumerate() {
            out.push_str(&format!(
                "      {{\"text\": \"{}\", \"done\": {}}}{}\n",
                json_esc(&it.text),
                if it.done { "true" } else { "false" },
                if ii + 1 < n.items.len() { "," } else { "" }
            ));
        }
        out.push_str("    ],\n");
        out.push_str(&format!("    \"elapsed\": {:.1},\n", n.elapsed));
        out.push_str(&format!("    \"created_at\": \"{}\"\n", json_esc(&n.created_at)));
        out.push_str(if ni + 1 < notes.len() { "  },\n" } else { "  }\n" });
    }
    out.push_str("]\n");
    let tmp = format!("{}.tmp", NOTES_FILE);
    let _ = fs::write(&tmp, out);
    let _ = fs::rename(tmp, NOTES_FILE);
}

fn run_llama_pty(user_text: &str) -> String {
    let model = if Path::new(MODEL_3B).exists() { MODEL_3B } else { MODEL_15B };
    let args = vec![
        cstr(LLAMA_CLI),
        cstr("-m"), cstr(model),
        cstr("-t"), cstr("4"),
        cstr("-c"), cstr("512"),
        cstr("-n"), cstr("256"),
        cstr("--temp"), cstr("0.2"),
        cstr("--color"), cstr("off"),
        cstr("--no-display-prompt"),
        cstr("-st"),
        cstr("-sys"), cstr(SYSTEM_PROMPT),
        cstr("-p"), cstr(user_text),
    ];
    let mut ptrs: Vec<*const c_char> = args.iter().map(|s| s.as_ptr()).collect();
    ptrs.push(std::ptr::null());

    let mut master: c_int = -1;
    let mut slave: c_int = -1;
    unsafe {
        if openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) != 0 {
            return String::new();
        }
        let pid = fork();
        if pid == 0 {
            close(master);
            setsid();
            dup2(slave, 0);
            dup2(slave, 1);
            dup2(slave, 2);
            if slave > 2 { close(slave); }
            execv(ptrs[0], ptrs.as_ptr());
            _exit(127);
        }
        close(slave);
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = read(master, chunk.as_mut_ptr() as *mut c_void, chunk.len());
            if n <= 0 { break; }
            buf.extend_from_slice(&chunk[..n as usize]);
            if buf.len() > 65536 { break; }
        }
        close(master);
        let mut status: c_int = 0;
        let _ = kill(pid, 15);
        waitpid(pid, &mut status, 0);
        String::from_utf8_lossy(&buf).into_owned()
    }
}

fn organize_with_ai(raw_text: &str) -> Note {
    let t0 = SystemTime::now();
    let out = run_llama_pty(raw_text);
    let elapsed = t0.elapsed().map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let json_slice = match (out.find('{'), out.rfind('}')) {
        (Some(a), Some(b)) if b > a => &out[a..=b],
        _ => "",
    };
    let mut cat = extract_json_str(json_slice, "category").unwrap_or_else(|| "riassunto".into()).to_lowercase();
    if cat.contains("spesa") || cat.contains("cucina") || cat.contains("aliment") || cat.contains("compr") {
        cat = "spesa".into();
    } else if cat.contains("todo") || cat.contains("fare") || cat.contains("task") {
        cat = "todo".into();
    } else if cat.contains("promem") || cat.contains("scaden") || cat.contains("appunt") {
        cat = "promemoria".into();
    } else if !["spesa", "todo", "promemoria", "riassunto"].contains(&cat.as_str()) {
        cat = "riassunto".into();
    }
    let title = extract_json_str(json_slice, "title").filter(|s| !s.trim().is_empty()).unwrap_or_else(|| {
        match cat.as_str() {
            "spesa" => "Lista della spesa",
            "todo" => "Cose da fare",
            "promemoria" => "Promemoria",
            _ => "Appunto",
        }.into()
    });
    let summary = extract_json_str(json_slice, "summary").unwrap_or_default();
    let mut items = extract_items_array(json_slice);
    if items.is_empty() {
        for part in raw_text.split([',', ';', '\n']) {
            let p = part.trim();
            if !p.is_empty() {
                items.push(NoteItem { text: p.into(), done: false });
            }
        }
    }
    let id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(1);
    let secs = (id / 1000) % 86400;
    let created_at = format!("{:02}:{:02}", (secs / 3600) % 24, (secs % 3600) / 60);
    Note { id, category: cat, title, summary, items, elapsed, created_at }
}

fn send_notify(title: &str, body: &str) {
    let t = title.replace('|', " ").replace('\n', " ");
    let b = body.replace('|', " ").replace('\n', " ");
    let _ = fs::write(NOTIFY_FIFO, format!("linux.desktop.raven-notes|{}|{}\n", t, b));
    let _ = Command::new("aplay")
        .args(["-q", "-D", "plughw:0,5", "/tmp/notif_chime.wav"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

struct AppState {
    notes: Vec<Note>,
    text_view: *mut GtkWidget,
    notes_box: *mut GtkWidget,
    status_label: *mut GtkWidget,
    go_btn: *mut GtkWidget,
    pending_note: Arc<Mutex<Option<Note>>>,
    busy: bool,
}

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn set_status(text: &str) {
    APP.with(|a| {
        if let Some(st) = a.borrow().as_ref() {
            let s = cstr(text);
            unsafe { gtk_label_set_text(st.status_label, s.as_ptr()); }
        }
    });
}

fn set_composer(text: &str) {
    APP.with(|a| {
        if let Some(st) = a.borrow().as_ref() {
            let s = cstr(text);
            unsafe {
                let buf = gtk_text_view_get_buffer(st.text_view);
                gtk_text_buffer_set_text(buf, s.as_ptr(), -1);
            }
        }
    });
}

fn get_composer() -> String {
    APP.with(|a| {
        if let Some(st) = a.borrow().as_ref() {
            unsafe {
                let buf = gtk_text_view_get_buffer(st.text_view);
                let mut s = [0u8; 80];
                let mut e = [0u8; 80];
                gtk_text_buffer_get_start_iter(buf, &mut s);
                gtk_text_buffer_get_end_iter(buf, &mut e);
                let ptr = gtk_text_buffer_get_text(buf, &s, &e, 0);
                if ptr.is_null() { return String::new(); }
                let out = CStr::from_ptr(ptr).to_string_lossy().into_owned();
                g_free(ptr as *mut c_void);
                return out;
            }
        }
        String::new()
    })
}

extern "C" fn on_chip_clicked(_btn: *mut GtkWidget, data: *mut c_void) {
    let idx = data as usize;
    let sample = match idx {
        0 => "latte uova pane comprare pasta pomodori caffe",
        1 => "domani chiamare marco pagare bolletta internet passare in farmacia prendere aspirina",
        _ => "riunione progetto linux telefono batteria oled luminosita minima widget ai notifiche interattive",
    };
    set_composer(sample);
}

extern "C" fn on_check_toggled(cb: *mut GtkWidget, data: *mut c_void) {
    let packed = data as usize;
    let ni = packed >> 16;
    let ii = packed & 0xFFFF;
    let active = unsafe { gtk_check_button_get_active(cb) != 0 };
    unsafe {
        let cls = cstr("done");
        if active {
            gtk_widget_add_css_class(cb, cls.as_ptr());
        } else {
            gtk_widget_remove_css_class(cb, cls.as_ptr());
        }
    }
    APP.with(|a| {
        if let Some(st) = a.borrow_mut().as_mut() {
            if let Some(n) = st.notes.get_mut(ni) {
                if let Some(it) = n.items.get_mut(ii) {
                    it.done = active;
                    save_notes(&st.notes);
                }
            }
        }
    });
}

extern "C" fn on_notify_clicked(_btn: *mut GtkWidget, data: *mut c_void) {
    let ni = data as usize;
    let pair = APP.with(|a| {
        a.borrow().as_ref().and_then(|st| st.notes.get(ni)).map(|n| {
            let body = if !n.summary.is_empty() { n.summary.clone() }
                else { n.items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>().join(", ") };
            (n.title.clone(), body)
        })
    });
    if let Some((t, b)) = pair {
        send_notify(&t, &b);
        set_status("Notifica inviata!");
    }
}

extern "C" fn on_delete_clicked(_btn: *mut GtkWidget, data: *mut c_void) {
    let ni = data as usize;
    APP.with(|a| {
        if let Some(st) = a.borrow_mut().as_mut() {
            if ni < st.notes.len() {
                st.notes.remove(ni);
                save_notes(&st.notes);
            }
        }
    });
    render_notes();
}

fn render_notes() {
    APP.with(|a| {
        let borrow = a.borrow();
        let Some(st) = borrow.as_ref() else { return };
        unsafe {
            loop {
                let child = gtk_widget_get_first_child(st.notes_box);
                if child.is_null() { break; }
                gtk_box_remove(st.notes_box, child);
            }
            if st.notes.is_empty() {
                let lbl = gtk_label_new(cstr("Nessuna nota salvata.\nScrivi parole a caso sopra e lascia fare all'AI locale!").as_ptr());
                gtk_label_set_wrap(lbl, 1);
                gtk_widget_add_css_class(lbl, cstr("empty").as_ptr());
                gtk_box_append(st.notes_box, lbl);
                return;
            }
            for (ni, n) in st.notes.iter().enumerate() {
                let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
                gtk_widget_add_css_class(card, cstr("card").as_ptr());
                gtk_widget_set_margin_bottom(card, 10);

                // Top row: badge + meta
                let top = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
                let badge_txt = match n.category.as_str() {
                    "spesa" => "🛒 SPESA",
                    "todo" => "✅ TO-DO",
                    "promemoria" => "⏰ PROMEMORIA",
                    _ => "📝 RIASSUNTO",
                };
                let badge = gtk_label_new(cstr(badge_txt).as_ptr());
                gtk_widget_add_css_class(badge, cstr("badge").as_ptr());
                gtk_widget_add_css_class(badge, cstr(&format!("cat-{}", n.category)).as_ptr());
                gtk_box_append(top, badge);

                let meta = gtk_label_new(cstr(&format!("{} · {:.1}s", n.created_at, n.elapsed)).as_ptr());
                gtk_widget_add_css_class(meta, cstr("note-meta").as_ptr());
                gtk_widget_set_hexpand(meta, 1);
                gtk_label_set_xalign(meta, 1.0);
                gtk_box_append(top, meta);
                gtk_box_append(card, top);

                let title = gtk_label_new(cstr(&n.title).as_ptr());
                gtk_widget_add_css_class(title, cstr("note-title").as_ptr());
                gtk_label_set_xalign(title, 0.0);
                gtk_label_set_wrap(title, 1);
                gtk_box_append(card, title);

                if !n.summary.is_empty() {
                    let sum = gtk_label_new(cstr(&n.summary).as_ptr());
                    gtk_widget_add_css_class(sum, cstr("note-summary").as_ptr());
                    gtk_label_set_xalign(sum, 0.0);
                    gtk_label_set_wrap(sum, 1);
                    gtk_box_append(card, sum);
                }

                for (ii, it) in n.items.iter().enumerate() {
                    let cb = gtk_check_button_new_with_label(cstr(&it.text).as_ptr());
                    if it.done {
                        gtk_check_button_set_active(cb, 1);
                        gtk_widget_add_css_class(cb, cstr("done").as_ptr());
                    }
                    let packed = (ni << 16) | (ii & 0xFFFF);
                    connect_signal(cb, "toggled", on_check_toggled, packed as *mut c_void);
                    gtk_box_append(card, cb);
                }

                let foot = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
                gtk_widget_set_margin_top(foot, 4);
                let nbtn = gtk_button_new_with_label(cstr("🔔 Notifica").as_ptr());
                gtk_widget_add_css_class(nbtn, cstr("mini").as_ptr());
                connect_signal(nbtn, "clicked", on_notify_clicked, ni as *mut c_void);
                gtk_box_append(foot, nbtn);

                let dbtn = gtk_button_new_with_label(cstr("🗑 Elimina").as_ptr());
                gtk_widget_add_css_class(dbtn, cstr("mini").as_ptr());
                gtk_widget_add_css_class(dbtn, cstr("danger").as_ptr());
                connect_signal(dbtn, "clicked", on_delete_clicked, ni as *mut c_void);
                gtk_box_append(foot, dbtn);

                gtk_box_append(card, foot);
                gtk_box_append(st.notes_box, card);
            }
        }
    });
}

extern "C" fn poll_pending(_data: *mut c_void) -> c_int {
    let mut got: Option<Note> = None;
    let still_busy = APP.with(|a| {
        if let Some(st) = a.borrow_mut().as_mut() {
            if let Ok(mut slot) = st.pending_note.lock() {
                if let Some(n) = slot.take() {
                    got = Some(n);
                    st.busy = false;
                    unsafe { gtk_widget_set_sensitive(st.go_btn, 1); }
                }
            }
            st.busy
        } else {
            false
        }
    });
    if let Some(n) = got {
        let elapsed = n.elapsed;
        APP.with(|a| {
            if let Some(st) = a.borrow_mut().as_mut() {
                st.notes.insert(0, n);
                st.notes.truncate(50);
                save_notes(&st.notes);
            }
        });
        set_composer("");
        set_status(&format!("Fatto in {:.1}s (100% offline)!", elapsed));
        render_notes();
        return 0; // stop polling
    }
    if still_busy { 1 } else { 0 }
}

extern "C" fn on_organize_clicked(_btn: *mut GtkWidget, _data: *mut c_void) {
    let text = get_composer().trim().to_string();
    if text.is_empty() {
        set_status("Scrivi prima qualche parola!");
        return;
    }
    let slot_opt = APP.with(|a| {
        if let Some(st) = a.borrow_mut().as_mut() {
            if st.busy { return None; }
            st.busy = true;
            unsafe { gtk_widget_set_sensitive(st.go_btn, 0); }
            Some(Arc::clone(&st.pending_note))
        } else {
            None
        }
    });
    let Some(slot) = slot_opt else { return };
    set_status("Qwen2.5-3B sta organizzando in locale...");
    thread::spawn(move || {
        let note = organize_with_ai(&text);
        if let Ok(mut g) = slot.lock() {
            *g = Some(note);
        }
    });
    unsafe { g_timeout_add(200, poll_pending, std::ptr::null_mut()); }
}

extern "C" fn on_activate(app: *mut GtkWidget, _data: *mut c_void) {
    unsafe {
        // Load AMOLED CSS
        let css = gtk_css_provider_new();
        let css_c = cstr(CSS);
        gtk_css_provider_load_from_string(css, css_c.as_ptr());
        let display = gdk_display_get_default();
        if !display.is_null() {
            gtk_style_context_add_provider_for_display(display, css, GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        g_object_unref(css);

        let win = gtk_application_window_new(app);
        gtk_window_set_title(win, cstr("Raven Notes").as_ptr());
        gtk_window_set_decorated(win, 0);
        gtk_window_maximize(win);
        gtk_window_set_default_size(win, 480, 960);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
        gtk_widget_set_margin_top(root, 16);
        gtk_widget_set_margin_bottom(root, 16);
        gtk_widget_set_margin_start(root, 14);
        gtk_widget_set_margin_end(root, 14);

        // Header
        let hdr = gtk_box_new(GTK_ORIENTATION_VERTICAL, 2);
        let htitle = gtk_label_new(cstr("Notes").as_ptr());
        gtk_widget_add_css_class(htitle, cstr("header-title").as_ptr());
        gtk_label_set_xalign(htitle, 0.0);
        let model_lbl = if Path::new(MODEL_3B).exists() { "●  QWEN 3B  ·  OFFLINE" } else { "●  QWEN 1.5B  ·  OFFLINE" };
        let hsub = gtk_label_new(cstr(model_lbl).as_ptr());
        gtk_widget_add_css_class(hsub, cstr("header-sub").as_ptr());
        gtk_label_set_xalign(hsub, 0.0);
        gtk_box_append(hdr, htitle);
        gtk_box_append(hdr, hsub);
        gtk_box_append(root, hdr);

        // Composer card
        let comp = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
        gtk_widget_add_css_class(comp, cstr("card").as_ptr());

        let tv = gtk_text_view_new();
        gtk_text_view_set_wrap_mode(tv, GTK_WRAP_WORD_CHAR);
        gtk_widget_set_size_request(tv, -1, 84);
        gtk_widget_add_css_class(tv, cstr("composer-view").as_ptr());
        gtk_box_append(comp, tv);

        let chips = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
        for (idx, lbl) in [(0usize, "SPESA"), (1, "TO-DO"), (2, "APPUNTI")] {
            let b = gtk_button_new_with_label(cstr(lbl).as_ptr());
            gtk_widget_add_css_class(b, cstr("chip").as_ptr());
            connect_signal(b, "clicked", on_chip_clicked, idx as *mut c_void);
            gtk_box_append(chips, b);
        }
        gtk_box_append(comp, chips);

        let go = gtk_button_new_with_label(cstr("●  Organizza").as_ptr());
        gtk_widget_add_css_class(go, cstr("primary").as_ptr());
        connect_signal(go, "clicked", on_organize_clicked, std::ptr::null_mut());
        gtk_box_append(comp, go);

        let status = gtk_label_new(cstr("").as_ptr());
        gtk_widget_add_css_class(status, cstr("status").as_ptr());
        gtk_label_set_xalign(status, 0.0);
        gtk_label_set_wrap(status, 1);
        gtk_box_append(comp, status);
        gtk_box_append(root, comp);

        // Scrollable notes list
        let sw = gtk_scrolled_window_new();
        gtk_scrolled_window_set_policy(sw, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
        gtk_widget_set_vexpand(sw, 1);
        let notes_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        gtk_scrolled_window_set_child(sw, notes_box);
        gtk_box_append(root, sw);

        gtk_window_set_child(win, root);

        APP.with(|a| {
            *a.borrow_mut() = Some(AppState {
                notes: load_notes(),
                text_view: tv,
                notes_box,
                status_label: status,
                go_btn: go,
                pending_note: Arc::new(Mutex::new(None)),
                busy: false,
            });
        });
        render_notes();
        gtk_window_present(win);
    }
}

fn main() {
    let id = cstr("os.cheip.raven.notes");
    unsafe {
        let app = gtk_application_new(id.as_ptr(), 0);
        connect_signal(app, "activate", on_activate, std::ptr::null_mut());
        let rc = g_application_run(app, 0, std::ptr::null_mut());
        g_object_unref(app);
        std::process::exit(rc);
    }
}
