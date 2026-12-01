//! Cheip Store: Android apps from a curated F-Droid list (catalog built by the
//! site workflow, scripts/store-catalog.py), the system apps that can be
//! removed and put back, and the phones in the shop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;

use serde::Deserialize;
use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel};

use crate::controller::{self, catalog, removed, FIXED_APPS, REMOVED, SYSTEM_APPS};
use crate::{AppWindow, PhoneItem, Settings, StoreG, StoreItem};

const CATALOG: &str = "https://cheipstudio-cmyk.github.io/cheip-os/store/catalog.json";

#[derive(Deserialize, Clone, Default)]
struct App {
    id: String,
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    size: u64,
    apk: String,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    icon: String,
}

#[derive(Deserialize, Clone, Default)]
struct Phone {
    name: String,
    price: String,
    #[serde(default)]
    note: String,
    url: String,
}

#[derive(Deserialize, Clone, Default)]
struct Catalog {
    apps: Vec<App>,
    #[serde(default)]
    phones: Vec<Phone>,
}

#[derive(Default)]
struct St {
    cat: Catalog,
    /// package -> (status text, progress 0..1)
    busy: HashMap<String, (String, f32)>,
    icons: HashMap<String, Image>,
    loaded: bool,
}

thread_local! {
    static ST: RefCell<St> = RefCell::new(St::default());
}

fn dir() -> PathBuf {
    let d = crate::media::cache_dir().join("store");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn size_text(b: u64) -> String {
    if b >= 1 << 20 {
        format!("{:.0} MB", b as f64 / 1048576.0)
    } else {
        format!("{} KB", (b / 1024).max(1))
    }
}

fn installed_android() -> Vec<String> {
    crate::system::android_apps().into_iter().map(|(p, _, _)| p).collect()
}

/// Load the removed system apps from prefs (call at start)
pub fn load_prefs(prefs: &std::collections::BTreeMap<String, String>) {
    if let Some(v) = prefs.get("removed_apps") {
        if let Ok(mut r) = REMOVED.lock() {
            // a built-in app removed by an older version comes back (Clock)
            *r = v.split(',').filter(|s| !s.is_empty() && !FIXED_APPS.contains(s)).map(String::from).collect();
        }
    }
}

pub fn push(ui: &AppWindow) {
    let g = ui.global::<StoreG>();
    let inst = installed_android();
    ST.with(|st| {
        let st = st.borrow();
        let apps: Vec<StoreItem> = st
            .cat
            .apps
            .iter()
            .map(|a| {
                let (action, busy, progress) = match st.busy.get(&a.id) {
                    Some((t, p)) => (t.clone(), true, *p),
                    None if inst.contains(&a.id) => ("Open".to_string(), false, 0.0),
                    None => ("Install".to_string(), false, 0.0),
                };
                let icon = st.icons.get(&a.id).cloned();
                StoreItem {
                    id: a.id.clone().into(),
                    glyph: SharedString::default(),
                    name: a.name.clone().into(),
                    summary: a.summary.clone().into(),
                    category: a.category.clone().into(),
                    version: a.version.clone().into(),
                    size: size_text(a.size).into(),
                    has_icon: icon.is_some(),
                    icon: icon.unwrap_or_default(),
                    action: action.into(),
                    busy,
                    progress,
                    fixed: false,
                }
            })
            .collect();
        // grouped by category (one heading each), in the catalog's order
        let mut apps = apps;
        let order: Vec<String> = {
            let mut o: Vec<String> = Vec::new();
            for a in &apps {
                if !o.contains(&a.category.to_string()) {
                    o.push(a.category.to_string());
                }
            }
            o
        };
        apps.sort_by_key(|a| order.iter().position(|c| c.as_str() == a.category.as_str()).unwrap_or(usize::MAX));
        g.set_apps(ModelRc::new(VecModel::from(apps)));
        let phones: Vec<PhoneItem> = st
            .cat
            .phones
            .iter()
            .map(|p| PhoneItem { name: p.name.clone().into(), price: p.price.clone().into(), note: p.note.clone().into(), url: p.url.clone().into() })
            .collect();
        g.set_phones(ModelRc::new(VecModel::from(phones)));
    });
    let system: Vec<StoreItem> = SYSTEM_APPS
        .iter()
        .map(|(id, name, _)| {
            let fixed = FIXED_APPS.contains(id);
            StoreItem {
                id: format!("sys:{id}").into(),
                glyph: controller::glyph(ui, id),
                name: (*name).into(),
                summary: (if fixed { "Part of Cheip OS" } else if removed(id) { "Removed" } else { "Updated with Cheip OS" }).into(),
                category: "System".into(),
                version: controller::VERSION.into(),
                size: SharedString::default(),
                icon: Image::default(),
                has_icon: false,
                action: (if removed(id) { "Install" } else { "Remove" }).into(),
                busy: false,
                progress: 0.0,
                fixed,
            }
        })
        .collect();
    g.set_system(ModelRc::new(VecModel::from(system)));
}

fn with_ui(f: impl FnOnce(&AppWindow) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = controller::ui_handle() {
            f(&ui);
        }
    });
}

fn set_busy(id: &str, text: Option<(String, f32)>) {
    let id = id.to_string();
    with_ui(move |ui| {
        ST.with(|st| {
            let mut st = st.borrow_mut();
            match text {
                Some(t) => st.busy.insert(id, t),
                None => st.busy.remove(&id),
            };
        });
        push(ui);
    });
}

fn refresh(ui: &AppWindow) {
    let g = ui.global::<StoreG>();
    push(ui);
    if ST.with(|s| s.borrow().loaded) {
        return;
    }
    g.set_loading(true);
    std::thread::spawn(|| {
        let cat: Option<Catalog> = ureq::get(CATALOG).timeout(std::time::Duration::from_secs(20)).call().ok().and_then(|r| r.into_json().ok());
        let Some(cat) = cat else {
            with_ui(|ui| {
                let g = ui.global::<StoreG>();
                g.set_loading(false);
                g.set_state("The Store needs the internet: connect to Wi-Fi".into());
            });
            return;
        };
        // icons, cached on the card
        let mut icons: Vec<(String, PathBuf)> = Vec::new();
        for a in &cat.apps {
            if a.icon.is_empty() {
                continue;
            }
            // v2: small PNGs from the site (the old F-Droid files could be WebP)
            let p = dir().join(format!("{}-v2.png", a.id));
            if !p.exists() {
                if let Ok(r) = ureq::get(&a.icon).timeout(std::time::Duration::from_secs(15)).call() {
                    let mut buf = Vec::new();
                    if r.into_reader().take(2 << 20).read_to_end(&mut buf).is_ok() {
                        let _ = std::fs::write(&p, &buf);
                    }
                }
            }
            if p.exists() {
                icons.push((a.id.clone(), p));
            }
        }
        with_ui(move |ui| {
            ST.with(|st| {
                let mut st = st.borrow_mut();
                st.cat = cat;
                st.loaded = true;
                for (id, p) in icons {
                    match Image::load_from_path(&p) {
                        Ok(img) => {
                            st.icons.insert(id, img);
                        }
                        // unreadable: fetched again next time
                        Err(_) => {
                            let _ = std::fs::remove_file(&p);
                        }
                    }
                }
            });
            let g = ui.global::<StoreG>();
            g.set_loading(false);
            g.set_state("".into());
            push(ui);
        });
    });
}

/// Download an APK with progress, check it, install it in Android
fn install(app: App) {
    std::thread::spawn(move || {
        let id = app.id.clone();
        set_busy(&id, Some(("Downloading…".into(), 0.0)));
        let path = dir().join(format!("{id}.apk"));
        let ok = (|| -> Option<()> {
            let r = ureq::get(&app.apk).timeout(std::time::Duration::from_secs(600)).call().ok()?;
            let total = r.header("Content-Length").and_then(|v| v.parse::<u64>().ok()).unwrap_or(app.size.max(1));
            let mut rd = r.into_reader();
            let mut f = std::fs::File::create(&path).ok()?;
            let mut buf = vec![0u8; 64 * 1024];
            let mut got = 0u64;
            let mut last = 0u64;
            use sha2::Digest;
            let mut h = sha2::Sha256::new();
            loop {
                let n = rd.read(&mut buf).ok()?;
                if n == 0 {
                    break;
                }
                f.write_all(&buf[..n]).ok()?;
                h.update(&buf[..n]);
                got += n as u64;
                if got - last > 256 * 1024 {
                    last = got;
                    set_busy(&id, Some((format!("Downloading {} of {}", size_text(got), size_text(total)), got as f32 / total as f32)));
                }
            }
            let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if !app.sha256.is_empty() && hex != app.sha256.to_lowercase() {
                let _ = std::fs::remove_file(&path);
                return None;
            }
            Some(())
        })();
        if ok.is_none() {
            set_busy(&id, None);
            with_ui(|ui| ui.global::<StoreG>().set_state("Download failed, try again".into()));
            return;
        }
        set_busy(&id, Some(("Starting Android, the first time takes a few minutes…".into(), 1.0)));
        // Android must be running for the install (first start: about 4
        // minutes on the Lumia 735, measured 01/12)
        crate::ctl_wl::ensure_android();
        let mut done = false;
        for n in 0..72 {
            if n == 1 {
                set_busy(&id, Some(("Installing…".into(), 1.0)));
            }
            if crate::system::run("waydroid", &["app", "install", &path.to_string_lossy()]) {
                done = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        let _ = std::fs::remove_file(&path);
        set_busy(&id, None);
        if !done {
            with_ui(|ui| ui.global::<StoreG>().set_state("Android did not take the app: try again in a minute".into()));
        } else {
            with_ui(|ui| {
                if let Some(st) = controller::shared() {
                    controller::push_apps(ui, &st.borrow());
                }
            });
        }
    });
}

fn set_removed(ui: &AppWindow, id: &str, gone: bool) {
    let list = {
        let mut r = REMOVED.lock().unwrap_or_else(|e| e.into_inner());
        r.retain(|x| x != id);
        if gone {
            r.push(id.to_string());
        }
        r.join(",")
    };
    if let Some(st) = controller::shared() {
        let mut s = st.borrow_mut();
        s.store.data.prefs.insert("removed_apps".into(), list);
        // its data goes with it
        if gone {
            match id {
                "notes" => s.store.data.notes.clear(),
                "calendar" => s.store.data.events.clear(),
                _ => {}
            }
        }
        s.store.data.dock.retain(|d| d != id);
        s.store.save();
        controller::push_apps(ui, &s);
    }
    push(ui);
}

pub fn wire(ui: &AppWindow) {
    let g = ui.global::<StoreG>();
    let w = ui.as_weak();
    g.on_refresh(move || {
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let w = ui.as_weak();
    g.on_act(move |id| {
        let Some(ui) = w.upgrade() else { return };
        if let Some(sys_id) = id.strip_prefix("sys:") {
            if FIXED_APPS.contains(&sys_id) {
                return;
            }
            let gone = !removed(sys_id);
            set_removed(&ui, sys_id, gone);
            return;
        }
        if !crate::ctl_wl::android_ready() {
            ui.global::<StoreG>().set_state("Android apps need Android: set it up in Settings, Android apps".into());
            crate::ctl_settings::go(&ui, "android");
            let w = ui.window().size().to_logical(ui.window().scale_factor());
            ui.global::<crate::Shell>().invoke_open_app("settings".into(), w.width / 2.0 - 28.0, 60.0, 56.0);
            return;
        }
        let app = ST.with(|st| st.borrow().cat.apps.iter().find(|a| a.id == id.as_str()).cloned());
        let Some(app) = app else { return };
        if installed_android().contains(&app.id) {
            // installed: the button opens it (remove is the small bin)
            let w = ui.window().size().to_logical(ui.window().scale_factor());
            ui.global::<crate::Shell>().invoke_open_app(app.id.clone().into(), w.width / 2.0 - 28.0, w.height / 2.0 - 28.0, 56.0);
            return;
        }
        install(app);
    });
    let w = ui.as_weak();
    g.on_remove(move |id| {
        let Some(_ui) = w.upgrade() else { return };
        let app = ST.with(|st| st.borrow().cat.apps.iter().find(|a| a.id == id.as_str()).cloned());
        let Some(app) = app else { return };
        if installed_android().contains(&app.id) {
            let pkg = app.id.clone();
            set_busy(&pkg, Some(("Removing…".into(), 1.0)));
            std::thread::spawn(move || {
                crate::ctl_wl::ensure_android();
                crate::system::run("waydroid", &["app", "remove", &pkg]);
                set_busy(&pkg, None);
                with_ui(|ui| {
                    if let Some(st) = controller::shared() {
                        controller::push_apps(ui, &st.borrow());
                    }
                });
            });
        }
    });
    let w = ui.as_weak();
    g.on_shop(move |url| {
        let Some(ui) = w.upgrade() else { return };
        crate::ctl_wl::open_url(&ui, url.as_str());
    });
}
