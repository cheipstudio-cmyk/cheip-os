//! Games on the screen: the state of Sudoku, 2048 and Mines turned into the
//! models of the Games global, callbacks, best score and level kept in prefs
use std::cell::RefCell;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::controller::{self, Shared};
use crate::games::{Mines, Sudoku, Twenty, SUDOKU_LEVELS};
use crate::{AppWindow, Games, MineCell, SudCell, TileCell};

thread_local! {
    static SUD: RefCell<Option<Sudoku>> = const { RefCell::new(None) };
    static TW: RefCell<Option<Twenty>> = const { RefCell::new(None) };
    static MI: RefCell<Option<Mines>> = const { RefCell::new(None) };
    static SUD_T0: RefCell<std::time::Instant> = RefCell::new(std::time::Instant::now());
    static MI_T0: RefCell<std::time::Instant> = RefCell::new(std::time::Instant::now());
}

fn pref(key: &str) -> Option<String> {
    controller::shared().and_then(|st| st.borrow().store.data.prefs.get(key).cloned())
}

fn save(key: &str, v: String) {
    if let Some(st) = controller::shared() {
        if let Ok(mut s) = st.try_borrow_mut() {
            s.store.data.prefs.insert(key.into(), v);
            s.store.save();
        }
    }
}

fn elapsed(t: std::time::Instant) -> String {
    let s = t.elapsed().as_secs();
    if s < 3600 {
        format!("{}:{:02}", s / 60, s % 60)
    } else {
        format!("{} h {} min", s / 3600, s / 60 % 60)
    }
}

fn push_sud(ui: &AppWindow) {
    let g = ui.global::<Games>();
    let sel = g.get_sud_sel();
    SUD.with(|s| {
        let s = s.borrow();
        let Some(s) = s.as_ref() else { return };
        let selv = if sel >= 0 { s.cells[sel as usize] } else { 0 };
        let cells: Vec<SudCell> = (0..81)
            .map(|i| {
                let peer = sel >= 0 && {
                    let (r, c, sr, sc) = (i / 9, i % 9, sel as usize / 9, sel as usize % 9);
                    r == sr || c == sc || (r / 3 == sr / 3 && c / 3 == sc / 3)
                };
                let notes: String = (1..=9u8).map(|d| if s.notes[i] & (1 << d) != 0 { char::from(b'0' + d) } else { ' ' }).collect::<String>();
                SudCell {
                    v: s.cells[i] as i32,
                    given: s.given[i],
                    bad: s.wrong(i),
                    notes: if s.notes[i] == 0 { "".into() } else { notes.split_whitespace().collect::<Vec<_>>().join(" ").into() },
                    same: selv != 0 && s.cells[i] == selv && i as i32 != sel,
                    peer,
                }
            })
            .collect();
        g.set_sud(ModelRc::new(VecModel::from(cells)));
        g.set_sud_done(ModelRc::new(VecModel::from((1..=9u8).map(|d| s.count(d) as i32).collect::<Vec<_>>())));
        g.set_sud_level(SUDOKU_LEVELS[s.level.min(3)].0.into());
        g.set_sud_mistakes(s.mistakes as i32);
        let won = s.solved();
        if won && !g.get_sud_won() {
            g.set_sud_time(SUD_T0.with(|t| elapsed(*t.borrow())).into());
        }
        g.set_sud_won(won);
    });
}

fn new_sudoku(ui: &AppWindow, level: usize) {
    let g = ui.global::<Games>();
    g.set_sud_busy(true);
    g.set_sud_won(false);
    save("sudoku_level", level.to_string());
    // the generator takes a moment on the phone: off the UI thread
    std::thread::spawn(move || {
        let s = Sudoku::new(level);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = controller::ui_handle() else { return };
            SUD.with(|x| *x.borrow_mut() = Some(s));
            SUD_T0.with(|t| *t.borrow_mut() = std::time::Instant::now());
            let g = ui.global::<Games>();
            g.set_sud_sel(-1);
            g.set_sud_busy(false);
            push_sud(&ui);
        });
    });
}

/// 2048: best score back to zero
pub fn reset_best(ui: &AppWindow) {
    save("2048_best", "0".into());
    TW.with(|t| {
        if let Some(t) = t.borrow_mut().as_mut() {
            t.best = 0;
        }
    });
    push_tw(ui);
}

fn push_tw(ui: &AppWindow) {
    let g = ui.global::<Games>();
    TW.with(|t| {
        let t = t.borrow();
        let Some(t) = t.as_ref() else { return };
        let cells: Vec<TileCell> = (0..16).map(|i| TileCell { v: t.cells[i] as i32, fresh: t.fresh == Some(i), merged: t.merged[i] }).collect();
        g.set_tw(ModelRc::new(VecModel::from(cells)));
        g.set_tw_score(t.score as i32);
        g.set_tw_best(t.best as i32);
        g.set_tw_over(t.over());
        g.set_tw_won(t.won);
    });
}

fn push_mi(ui: &AppWindow) {
    let g = ui.global::<Games>();
    MI.with(|m| {
        let m = m.borrow();
        let Some(m) = m.as_ref() else { return };
        let lost = m.lost.is_some();
        let cells: Vec<MineCell> = (0..m.mine.len())
            .map(|i| MineCell {
                open: m.open[i] || (lost && m.mine[i]),
                flag: m.flag[i] && !(lost && m.mine[i] && !m.flag[i]),
                mine: m.mine[i] && (lost || m.won),
                near: m.near[i] as i32,
                boom: m.lost == Some(i),
            })
            .collect();
        g.set_mi(ModelRc::new(VecModel::from(cells)));
        g.set_mi_cols(m.cols as i32);
        g.set_mi_rows(m.rows as i32);
        g.set_mi_flags(m.flags_left());
        g.set_mi_lost(lost);
        if m.won && !g.get_mi_won() {
            g.set_mi_time(MI_T0.with(|t| elapsed(*t.borrow())).into());
        }
        g.set_mi_won(m.won);
        g.set_mi_level(m.level as i32);
    });
}

pub fn wire(ui: &AppWindow, _st: &Shared) {
    let g = ui.global::<Games>();
    // Sudoku
    let lvl: usize = pref("sudoku_level").and_then(|v| v.parse().ok()).unwrap_or(1);
    SUD.with(|x| *x.borrow_mut() = Some(Sudoku::new(lvl)));
    push_sud(ui);
    g.on_sud_new(|l| {
        let Some(ui) = controller::ui_handle() else { return };
        let cur = SUD.with(|s| s.borrow().as_ref().map(|s| s.level).unwrap_or(1));
        new_sudoku(&ui, if l < 0 { cur } else { l as usize });
    });
    g.on_sud_tap(|i| {
        let Some(ui) = controller::ui_handle() else { return };
        ui.global::<Games>().set_sud_sel(i);
        push_sud(&ui);
    });
    g.on_sud_digit(|d| {
        let Some(ui) = controller::ui_handle() else { return };
        let g = ui.global::<Games>();
        let sel = g.get_sud_sel();
        if sel < 0 {
            controller::toast(&ui, "Tap a square first");
            return;
        }
        let notes = g.get_sud_notes();
        let ok = SUD.with(|s| {
            let mut s = s.borrow_mut();
            let Some(s) = s.as_mut() else { return true };
            if notes {
                s.toggle_note(sel as usize, d as u8);
                true
            } else {
                s.put(sel as usize, d as u8)
            }
        });
        if !ok {
            crate::feedback::vibrate(40);
        }
        push_sud(&ui);
    });
    g.on_sud_erase(|| {
        let Some(ui) = controller::ui_handle() else { return };
        let sel = ui.global::<Games>().get_sud_sel();
        if sel >= 0 {
            SUD.with(|s| {
                if let Some(s) = s.borrow_mut().as_mut() {
                    s.put(sel as usize, 0);
                }
            });
            push_sud(&ui);
        }
    });
    g.on_sud_hint(|| {
        let Some(ui) = controller::ui_handle() else { return };
        let sel = ui.global::<Games>().get_sud_sel().max(0) as usize;
        let at = SUD.with(|s| s.borrow_mut().as_mut().and_then(|s| s.hint(sel)));
        if let Some(i) = at {
            ui.global::<Games>().set_sud_sel(i as i32);
        }
        push_sud(&ui);
    });
    // 2048
    let best: u32 = pref("2048_best").and_then(|v| v.parse().ok()).unwrap_or(0);
    TW.with(|x| *x.borrow_mut() = Some(Twenty::new(best)));
    push_tw(ui);
    g.on_tw_swipe(|dir| {
        let Some(ui) = controller::ui_handle() else { return };
        let best = TW.with(|t| {
            let mut t = t.borrow_mut();
            let t = t.as_mut()?;
            let old = t.best;
            t.slide(dir as u8);
            (t.best != old).then_some(t.best)
        });
        if let Some(b) = best {
            save("2048_best", b.to_string());
        }
        push_tw(&ui);
    });
    g.on_tw_new(|| {
        let Some(ui) = controller::ui_handle() else { return };
        let best = TW.with(|t| t.borrow().as_ref().map(|t| t.best).unwrap_or(0));
        TW.with(|x| *x.borrow_mut() = Some(Twenty::new(best)));
        push_tw(&ui);
    });
    // Mines
    let ml: usize = pref("mines_level").and_then(|v| v.parse().ok()).unwrap_or(0);
    MI.with(|x| *x.borrow_mut() = Some(Mines::new(ml)));
    push_mi(ui);
    g.on_mi_new(|l| {
        let Some(ui) = controller::ui_handle() else { return };
        let cur = MI.with(|m| m.borrow().as_ref().map(|m| m.level).unwrap_or(0));
        let l = if l < 0 { cur } else { l as usize };
        save("mines_level", l.to_string());
        MI.with(|x| *x.borrow_mut() = Some(Mines::new(l)));
        MI_T0.with(|t| *t.borrow_mut() = std::time::Instant::now());
        ui.global::<Games>().set_mi_won(false);
        push_mi(&ui);
    });
    g.on_mi_tap(|i| {
        let Some(ui) = controller::ui_handle() else { return };
        let boom = MI.with(|m| {
            let mut m = m.borrow_mut();
            let Some(m) = m.as_mut() else { return false };
            if !m.started {
                MI_T0.with(|t| *t.borrow_mut() = std::time::Instant::now());
            }
            m.reveal(i as usize);
            m.lost.is_some()
        });
        if boom {
            crate::feedback::vibrate(120);
        }
        push_mi(&ui);
    });
    g.on_mi_long(|i| {
        let Some(ui) = controller::ui_handle() else { return };
        MI.with(|m| {
            if let Some(m) = m.borrow_mut().as_mut() {
                m.toggle_flag(i as usize);
            }
        });
        crate::feedback::vibrate(15);
        push_mi(&ui);
    });
}
