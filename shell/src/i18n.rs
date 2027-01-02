//! Words the Rust code shows (Settings rows, page titles), translated with
//! the same files as the interface: translations/<lang>/LC_MESSAGES/cheip-shell.po,
//! built into the program (build.rs lists them). The interface's own words
//! (@tr in the .slint files) are switched by Slint itself.

use std::collections::HashMap;
use std::sync::Mutex;

include!(concat!(env!("OUT_DIR"), "/langs.rs"));

/// A sentence with values in it, cut at its values: the pieces, the number
/// of the value after each piece, the translation
type Pattern = (Vec<String>, Vec<usize>, String);

struct Words {
    code: String,
    map: HashMap<String, String>,
    patterns: Vec<Pattern>,
}

static CUR: Mutex<Option<Words>> = Mutex::new(None);

impl Words {
    fn new(code: &str, po: &str) -> Self {
        let map = parse(po);
        let mut patterns: Vec<Pattern> = map.iter().filter_map(|(k, v)| pattern(k).map(|(p, n)| (p, n, v.clone()))).collect();
        // the longest wording first: it is the most precise
        patterns.sort_by_key(|p| std::cmp::Reverse(p.0.iter().map(|x| x.len()).sum::<usize>()));
        Self { code: code.into(), map, patterns }
    }

    /// The translation: of the word as written, or of the sentence it is
    /// with its values in place ("Connected to Home" is "Connected to %1")
    fn find(&self, s: &str) -> Option<String> {
        if let Some(v) = self.map.get(s) {
            return Some(v.clone());
        }
        self.patterns.iter().find_map(|(parts, order, to)| {
            let mut rest = s.strip_prefix(parts[0].as_str())?;
            let mut out = to.clone();
            for (i, n) in order.iter().enumerate() {
                let next = parts[i + 1].as_str();
                let last = i + 1 == order.len();
                let end = if last { rest.len().checked_sub(next.len()).filter(|e| rest.is_char_boundary(*e) && &rest[*e..] == next)? } else { rest.find(next)? };
                let value = &rest[..end];
                if value.is_empty() {
                    return None;
                }
                out = out.replace(&format!("%{n}"), &mark(&self.code, &self.map.get(value).cloned().unwrap_or_else(|| value.to_string())));
                rest = &rest[end + next.len()..];
            }
            Some(out)
        })
    }
}

/// Cut "Connected to %1" at its values. None for a text without values, or
/// with too few words of its own to know it by
fn pattern(k: &str) -> Option<(Vec<String>, Vec<usize>)> {
    let (mut parts, mut order, mut cur) = (vec![], vec![], String::new());
    let mut it = k.chars().peekable();
    while let Some(c) = it.next() {
        match it.peek().and_then(|d| d.to_digit(10)) {
            Some(d) if c == '%' && d > 0 => {
                it.next();
                parts.push(std::mem::take(&mut cur));
                order.push(d as usize);
            }
            _ => cur.push(c),
        }
    }
    parts.push(cur);
    let letters: usize = parts.iter().map(|p| p.chars().filter(|c| c.is_alphabetic()).count()).sum();
    (!order.is_empty() && letters >= 6 && parts[1..parts.len() - 1].iter().all(|p| !p.is_empty())).then_some((parts, order))
}

/// The languages there is a file for: (code, name in that language)
pub fn languages() -> Vec<(&'static str, &'static str)> {
    let mut v = vec![("en", "English")];
    v.extend(LANGS.iter().map(|(code, name, _)| (*code, *name)));
    v
}

fn unescape(s: &str) -> String {
    s.replace("\\\"", "\"").replace("\\n", "\n").replace("\\\\", "\\")
}

fn parse(po: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut id: Option<String> = None;
    // entries with a context (the one-letter weekdays) are Slint's alone
    let mut ctx = false;
    for line in po.lines() {
        if line.starts_with("msgctxt ") {
            ctx = true;
        } else if let Some(v) = line.strip_prefix("msgid \"").and_then(|v| v.strip_suffix('"')) {
            id = if ctx { None } else { Some(unescape(v)) };
            ctx = false;
        } else if let Some(v) = line.strip_prefix("msgstr \"").and_then(|v| v.strip_suffix('"')) {
            if let Some(k) = id.take() {
                if !k.is_empty() && !v.is_empty() {
                    map.insert(k, unescape(v));
                }
            }
        }
    }
    map
}

/// Switch the language of the Rust words and of the interface ("en" or "":
/// the words as written)
pub fn set(lang: &str) {
    let found = LANGS.iter().find(|(code, _, _)| *code == lang);
    *CUR.lock().unwrap_or_else(|e| e.into_inner()) = found.map(|(code, _, po)| Words::new(code, po));
    let _ = slint::select_bundled_translation(if found.is_some() { lang } else { "" });
}

fn is_rtl(lang: &str) -> bool {
    matches!(lang, "ckb" | "ar" | "fa" | "ur" | "he")
}

/// Written from right to left: the pages are mirrored (Theme.rtl)
pub fn rtl() -> bool {
    is_rtl(&current())
}

/// A value inside a sentence written from right to left: "6\u{b0}", "+39 02
/// 1234" and "1.2 GHz" keep their order between two invisible marks
fn mark(lang: &str, v: &str) -> String {
    let own = |c: char| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fefc}');
    if is_rtl(lang) && v.chars().any(|c| c.is_ascii_digit()) && !v.chars().any(own) { format!("\u{200e}{v}\u{200e}") } else { v.to_string() }
}

/// The current language code ("en" when none is set)
pub fn current() -> String {
    CUR.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|w| w.code.clone()).unwrap_or_else(|| "en".into())
}

/// A sentence with values in it: %1, %2... in the text (so that each
/// language can put them where it needs them). The last value goes in
/// first: a file name like a%20b.pdf, usually %1, is not taken for a %2
pub fn trf(s: &str, values: &[&str]) -> String {
    let mut t = tr(s);
    let lang = current();
    for (i, v) in values.iter().enumerate().rev() {
        t = t.replace(&format!("%{}", i + 1), &mark(&lang, v));
    }
    t
}

/// The word in the current language, or as written when there is no
/// translation for it
pub fn tr(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    CUR.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|w| w.find(s)).unwrap_or_else(|| s.to_string())
}

/// "2 h 5 min", "35 min", "3 h"
pub fn hours(h: i64, m: i64) -> String {
    match (h, m) {
        (0, m) => trf("%1 min", &[&m.to_string()]),
        (h, 0) => trf("%1 h", &[&h.to_string()]),
        (h, m) => trf("%1 h %2 min", &[&h.to_string(), &m.to_string()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_with_values() {
        let w = Words::new("xx", "msgid \"Connected to %1\"\nmsgstr \"%1: verbunden\"\n\nmsgid \"Moved %1 to %2\"\nmsgstr \"%2 <- %1\"\n\nmsgid \"%1 h\"\nmsgstr \"%1 std\"\n\nmsgid \"Home\"\nmsgstr \"Zuhause\"\n");
        assert_eq!(w.find("Connected to Cafe 7").as_deref(), Some("Cafe 7: verbunden"));
        assert_eq!(w.find("Connected to Home").as_deref(), Some("Zuhause: verbunden"));
        assert_eq!(w.find("Moved a b to c").as_deref(), Some("c <- a b"));
        assert_eq!(w.find("Connected to "), None);
        // too short to be known by its words: only when asked for as it is
        assert_eq!(w.find("mp3 h"), None);
        assert_eq!(w.find("%1 h").as_deref(), Some("%1 std"));
    }
}

#[test]
fn percent_in_a_value() {
    let (name, folder) = ("a%20b.pdf", "Downloads");
    assert_eq!(trf("%1 is in %2", &[name, folder]), "a%20b.pdf is in Downloads");
}
