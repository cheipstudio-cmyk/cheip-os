//! What each app may use: camera, microphone, network. One list for the
//! three kinds of app, shown and switched in Settings > Apps > the app (and,
//! for Store apps, in their Store page).
//!
//! - Cheip OS' own apps: on until turned off. The interface checks before
//!   it opens the camera, records sound or goes online for that app.
//! - Linux apps from the Store: camera and microphone off until turned on,
//!   network on. Enforced by the sandbox they start in.
//! - Android apps: their own permissions live in Android, read and changed
//!   there (see ctl_settings, the helper's "android perm").
//!
//! Kept in the preferences as "perms": `app:what=1,app:what=0`. Notifications
//! stay where they were ("notif_off"): the same switch as in Notifications.

use std::collections::HashMap;

fn parse(t: &str) -> HashMap<String, bool> {
    t.split(',').filter_map(|e| e.split_once('=')).map(|(k, v)| (k.to_string(), v == "1")).collect()
}

fn dump(m: &HashMap<String, bool>) -> String {
    let mut v: Vec<String> = m.iter().map(|(k, on)| format!("{k}={}", *on as u8)).collect();
    v.sort();
    v.join(",")
}

fn load() -> HashMap<String, bool> {
    if let Some(st) = crate::controller::shared() {
        if let Ok(s) = st.try_borrow() {
            return parse(s.store.data.prefs.get("perms").map(|x| x.as_str()).unwrap_or(""));
        }
    }
    HashMap::new()
}

/// The choice when nothing was chosen
pub fn default(app: &str, what: &str) -> bool {
    // The native Sound Recorder exists to record from the microphone
    if app == "linux.gnome-sound-recorder" && what == "mic" {
        return true;
    }
    !(app.starts_with("linux.") && matches!(what, "cam" | "mic"))
}

pub fn allowed(app: &str, what: &str) -> bool {
    load().get(&format!("{app}:{what}")).copied().unwrap_or_else(|| default(app, what))
}

pub fn set(app: &str, what: &str, on: bool) {
    let mut m = load();
    if on == default(app, what) {
        m.remove(&format!("{app}:{what}"));
    } else {
        m.insert(format!("{app}:{what}"), on);
    }
    let text = dump(&m);
    if let Some(st) = crate::controller::shared() {
        if let Ok(mut s) = st.try_borrow_mut() {
            s.store.data.prefs.insert("perms".into(), text);
            s.store.save();
        }
    }
}

/// (key, name, what it is for) of what a Cheip app or a Store Linux app
/// uses, for its page. Android apps have their own list
pub fn of(app: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    const CAM: (&str, &str, &str) = ("cam", "Camera", "Take photos and videos");
    const MIC: (&str, &str, &str) = ("mic", "Microphone", "Record sound");
    const NET: (&str, &str, &str) = ("net", "Network", "Wi-Fi and mobile data");
    const NOTIF: (&str, &str, &str) = ("notif", "Notifications", "Show in the shade and on the lock screen");
    if app.starts_with("linux.") {
        return vec![CAM, MIC, NET];
    }
    match app {
        "camera" => vec![CAM, MIC],
        "browser" => vec![NET],
        // Calendar: the network only for calendars added by their link
        "mail" | "novagram" | "store" | "calendar" => vec![NET, NOTIF],
        "weather" | "radio" | "maps" | "code" => vec![NET],
        "phone" | "messages" | "files" | "settings" => vec![NOTIF],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_text() {
        assert!(default("mail", "net"));
        assert!(default("linux.foo", "net"));
        assert!(!default("linux.foo", "cam"));
        assert!(!default("linux.foo", "mic"));
        let m = parse("camera:cam=0,linux.foo:mic=1,bad");
        assert_eq!(m.get("camera:cam"), Some(&false));
        assert_eq!(m.get("linux.foo:mic"), Some(&true));
        assert_eq!(m.len(), 2);
        assert_eq!(dump(&m), "camera:cam=0,linux.foo:mic=1");
        assert_eq!(of("linux.foo").len(), 3);
        assert!(default("linux.gnome-sound-recorder", "mic"));
        assert!(!default("linux.foo", "mic"));
        assert!(of("camera").iter().any(|p| p.0 == "mic"));
        assert!(of("calculator").is_empty());
        assert!(of("calendar").iter().any(|p| p.0 == "net"));
    }
}
