//! The on-screen keyboard: the layouts added in Settings > Keyboard, the one
//! shown now, and the emoji.

use crate::controller::{shared, State};
use crate::{AppWindow, Kbd, KbdLayout};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

/// Every layout there is: id, name, what it is
const ALL: [(&str, &str, &str); 2] = [("latin", "English", "QWERTY"), ("ckb", "کوردی", "سۆرانی")];
/// In the store: the ones added, in order, and the one shown last
const ADDED: &str = "kbd_layouts";
const SHOWN: &str = "kbd_layout";
const RECENT: &str = "kbd_emoji";

/// One group a line: the sign of its tab, then its emoji
const EMOJI: &str = include_str!("emoji.txt");
/// The last emoji used: four rows of eight
const KEPT: usize = 32;

fn find(id: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    ALL.iter().find(|l| l.0 == id)
}

/// The layouts of a saved list, without unknown or double ones; never none
fn added(saved: Option<&String>) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for id in saved.map(String::as_str).unwrap_or("latin").split(',') {
        if let Some(l) = find(id) {
            if !v.contains(&l.0) {
                v.push(l.0);
            }
        }
    }
    if v.is_empty() {
        v.push(ALL[0].0);
    }
    v
}

/// What is saved, on the screen
pub fn push(ui: &AppWindow, s: &State) {
    let p = &s.store.data.prefs;
    let v = added(p.get(ADDED));
    let shown = p.get(SHOWN).map(String::as_str).filter(|i| v.contains(i)).unwrap_or(v[0]);
    let k = ui.global::<Kbd>();
    let list: Vec<KbdLayout> = v.iter().filter_map(|i| find(i)).map(|l| KbdLayout { id: l.0.into(), name: l.1.into(), detail: l.2.into() }).collect();
    k.set_layouts(ModelRc::new(VecModel::from(list)));
    k.set_can_add(v.len() < ALL.len());
    if k.get_layout().as_str() != shown {
        k.set_symbols(false);
        k.set_sym2(false);
        k.set_pad(false);
        k.set_shift(false);
        k.set_layout(shown.into());
    }
}

fn save(ui: &AppWindow, s: &mut State, list: &[&str], shown: &str) {
    s.store.data.prefs.insert(ADDED.into(), list.join(","));
    s.store.data.prefs.insert(SHOWN.into(), shown.into());
    s.store.save();
    push(ui, s);
}

fn with(ui: &AppWindow, f: impl FnOnce(&AppWindow, &mut State)) {
    if let Some(st) = shared() {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(ui, &mut s);
        }
    }
}

fn add_to(ui: &AppWindow, s: &mut State, id: &str) {
    let mut v = added(s.store.data.prefs.get(ADDED));
    if let Some(l) = find(id) {
        if !v.contains(&l.0) {
            v.push(l.0);
        }
        save(ui, s, &v, l.0);
    }
}

/// A layout added and shown (its language was chosen). Call it with the state free
pub fn add(ui: &AppWindow, id: &str) {
    with(ui, |ui, s| add_to(ui, s, id));
}

fn full_name(l: &(&str, &str, &str)) -> String {
    format!("{} ({})", l.1, l.2)
}

/// The sheet of "Add keyboard": what is not there yet
pub fn not_added(s: &State) -> Vec<String> {
    let v = added(s.store.data.prefs.get(ADDED));
    ALL.iter().filter(|l| !v.contains(&l.0)).map(full_name).collect()
}

/// One of them chosen
pub fn add_named(ui: &AppWindow, s: &mut State, name: &str) {
    if let Some(l) = ALL.iter().find(|l| full_name(l) == name) {
        add_to(ui, s, l.0);
    }
}

/// The groups of emoji: the sign of the tab and the emoji
fn groups() -> Vec<(&'static str, Vec<&'static str>)> {
    EMOJI
        .lines()
        .filter_map(|l| {
            let mut w = l.split(' ');
            Some((w.next()?, w.collect()))
        })
        .collect()
}

/// Rows of `cols`, the last one filled up so that its emoji keep their width
fn rows<S: AsRef<str>>(list: &[S], cols: usize) -> Vec<Vec<SharedString>> {
    list.chunks(cols.max(1))
        .map(|c| {
            let mut r: Vec<SharedString> = c.iter().map(|e| e.as_ref().into()).collect();
            r.resize(cols.max(1), SharedString::new());
            r
        })
        .collect()
}

/// The emoji just used goes first
fn used(old: &str, new: &str) -> String {
    std::iter::once(new).chain(old.split(' ').filter(|e| !e.is_empty() && *e != new)).take(KEPT).collect::<Vec<_>>().join(" ")
}

/// A tab of the emoji: 0 the last used, then the groups; -1 the first with something in it
fn show(ui: &AppWindow, tab: i32, cols: i32) {
    let recent = shared().and_then(|st| st.try_borrow().ok().and_then(|s| s.store.data.prefs.get(RECENT).cloned())).unwrap_or_default();
    let recent: Vec<&str> = recent.split(' ').filter(|e| !e.is_empty()).collect();
    let g = groups();
    let tab = if tab < 0 { usize::from(recent.is_empty()) } else { (tab as usize).min(g.len()) };
    let list = if tab == 0 { rows(&recent, cols as usize) } else { rows(&g[tab - 1].1, cols as usize) };
    let k = ui.global::<Kbd>();
    if k.get_emoji_tabs().row_count() != g.len() + 1 {
        let tabs: Vec<SharedString> = std::iter::once("".into()).chain(g.iter().map(|x| x.0.into())).collect();
        k.set_emoji_tabs(ModelRc::new(VecModel::from(tabs)));
    }
    k.set_emoji_tab(tab as i32);
    k.set_emoji_rows(ModelRc::new(VecModel::from(list.into_iter().map(|r| ModelRc::new(VecModel::from(r))).collect::<Vec<_>>())));
}

/// How many codes one backspace takes away at the end of this text. A letter is
/// one; an emoji can be many (❤️ is a heart and an unseen mark), and all go at once
fn behind(text: &str) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    let Some(last) = text.graphemes(true).next_back() else { return 1 };
    let first = last.chars().next().unwrap_or(' ');
    let emoji = last.chars().any(|c| matches!(c, '\u{fe0f}' | '\u{20e3}' | '\u{1f1e6}'..='\u{1f1ff}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}'))
        // joined ones; in Arabic script the same joiner can follow a letter
        || (last.contains('\u{200d}') && first >= '\u{203c}' && !first.is_alphabetic());
    if emoji { last.chars().count() } else { 1 }
}

/// Backspaces for the sign before the cursor of the focused field
#[cfg(feature = "native")]
pub fn backspaces(window: &slint::Window) -> usize {
    use i_slint_core::{items::TextInput, window::WindowInner};
    let item = WindowInner::from_pub(window).focus_item.borrow().upgrade();
    let Some(field) = item.and_then(|i| i.downcast::<TextInput>()) else { return 1 };
    let field = field.as_pin_ref();
    if field.has_selection() {
        return 1;
    }
    let text = field.text();
    behind(&text[..field.cursor_position(&text)])
}

/// The keyboard's callbacks, once at the start
pub fn wire(ui: &AppWindow) {
    let k = ui.global::<Kbd>();
    let font = crate::fonts::emoji();
    k.set_has_emoji(!font.is_empty());
    k.set_emoji_font(font.into());
    let w = ui.as_weak();
    k.on_layout_next(move || {
        let Some(ui) = w.upgrade() else { return };
        with(&ui, |ui, s| {
            let v = added(s.store.data.prefs.get(ADDED));
            let now = ui.global::<Kbd>().get_layout();
            let i = v.iter().position(|x| *x == now.as_str()).unwrap_or(0);
            save(ui, s, &v, v[(i + 1) % v.len()]);
        });
    });
    let w = ui.as_weak();
    k.on_layout_picked(move |id| {
        let Some(ui) = w.upgrade() else { return };
        with(&ui, |ui, s| {
            let v = added(s.store.data.prefs.get(ADDED));
            save(ui, s, &v, id.as_str());
        });
    });
    let w = ui.as_weak();
    k.on_layout_removed(move |id| {
        let Some(ui) = w.upgrade() else { return };
        with(&ui, |ui, s| {
            let mut v = added(s.store.data.prefs.get(ADDED));
            if v.len() > 1 {
                v.retain(|x| *x != id.as_str());
                let now = ui.global::<Kbd>().get_layout();
                let shown = if v.contains(&now.as_str()) { now.to_string() } else { v[0].to_string() };
                save(ui, s, &v, &shown);
            }
        });
    });
    let w = ui.as_weak();
    k.on_open_settings(move || {
        let Some(ui) = w.upgrade() else { return };
        let k = ui.global::<Kbd>();
        k.set_closing(k.get_closing().wrapping_add(1));
        // the key that was held is still at work: a moment later
        let w = ui.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            if let Some(ui) = w.upgrade() {
                crate::controller::open_settings_page(&ui, "keyboard");
            }
        });
    });
    let w = ui.as_weak();
    k.on_emoji_show(move |tab, cols| {
        if let Some(ui) = w.upgrade() {
            show(&ui, tab, cols);
        }
    });
    let w = ui.as_weak();
    k.on_emoji_typed(move |e| {
        let Some(ui) = w.upgrade() else { return };
        ui.global::<Kbd>().invoke_key(e.clone());
        with(&ui, |_, s| {
            let old = s.store.data.prefs.get(RECENT).cloned().unwrap_or_default();
            let new = used(&old, e.as_str());
            if new != old {
                s.store.data.prefs.insert(RECENT.into(), new);
                s.store.save();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_list_never_leaves_no_keyboard() {
        assert_eq!(added(None), ["latin"]);
        assert_eq!(added(Some(&"".into())), ["latin"]);
        assert_eq!(added(Some(&"xx".into())), ["latin"]);
        assert_eq!(added(Some(&"ckb".into())), ["ckb"]);
        assert_eq!(added(Some(&"ckb,latin,ckb,xx".into())), ["ckb", "latin"]);
    }

    #[test]
    fn every_emoji_once_and_in_full_rows() {
        let g = groups();
        assert_eq!(g.len(), 9);
        let mut all: Vec<&str> = g.iter().flat_map(|x| x.1.iter().copied()).collect();
        assert!(all.len() > 1500 && all.iter().all(|e| !e.is_empty()));
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
        let r = rows(&g[0].1, 8);
        assert!(r.iter().all(|r| r.len() == 8));
        assert_eq!(r.iter().flatten().filter(|e| !e.is_empty()).count(), g[0].1.len());
    }

    #[test]
    fn backspace_takes_a_whole_emoji() {
        for (t, n) in [("", 1), ("سڵاو", 1), ("سڵاو 🍕", 1), ("سڵاو❤️", 2), ("☺️", 2), ("👍🏽", 2), ("🇮🇶", 2), ("1️⃣", 3), ("🏴\u{200d}☠️", 4), ("ه\u{200d}", 1), ("ه\u{200c}", 1), ("ێ", 1), ("e\u{301}", 1)] {
            assert_eq!(behind(t), n, "{t}");
        }
        // every emoji of the keyboard, after Kurdish, after itself, in a row
        for e in groups().iter().flat_map(|g| g.1.iter().copied()) {
            let n = e.chars().count();
            for t in [format!("سڵاو{e}"), format!("سڵاو {e}{e}"), format!("🇮🇶{e}"), format!("ه\u{200c}{e}")] {
                assert_eq!(behind(&t), n, "{t}");
            }
        }
    }

    #[test]
    fn the_last_emoji_goes_first() {
        assert_eq!(used("", "😀"), "😀");
        assert_eq!(used("😀 🐻", "🐻"), "🐻 😀");
        let many = (0..40).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
        assert_eq!(used(&many, "😀").split(' ').count(), KEPT);
    }
}
