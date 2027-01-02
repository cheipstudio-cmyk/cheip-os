//! Letters the interface's own font does not have: Arabic script (Kurdish,
//! Arabic) and some signs of the keyboard. The fonts are built in, because a
//! phone's system fonts often have neither.

use slint::fontique_012::fontique::{Blob, FallbackKey, GenericFamily, Script};
use std::sync::Arc;

const ARABIC: [&[u8]; 4] = [
    include_bytes!("../fonts/NotoNaskhArabicUI-Regular.ttf"),
    include_bytes!("../fonts/NotoNaskhArabicUI-Medium.ttf"),
    include_bytes!("../fonts/NotoNaskhArabicUI-SemiBold.ttf"),
    include_bytes!("../fonts/NotoNaskhArabicUI-Bold.ttf"),
];
const SIGNS: &[u8] = include_bytes!("../fonts/CheipSymbols-Regular.ttf");

/// The system's font with emoji: its name, empty without one
pub fn emoji() -> String {
    let mut fonts = slint::fontique_012::shared_collection();
    // without one the system names any other font here: only its name tells
    let ids: Vec<_> = fonts.generic_families(GenericFamily::Emoji).collect();
    ids.into_iter().filter_map(|id| fonts.family_name(id).map(str::to_string)).find(|n| n.to_lowercase().contains("emoji")).unwrap_or_default()
}

/// The order letters are looked for: the system's first font, then emoji, then
/// the built-in ones, then the rest. Old fonts of the rest (Terminus) have a few
/// emoji of their own, small and grey
fn order<T: Copy + PartialEq>(system: &[T], emoji: Option<T>, built_in: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for id in system.iter().take(1).copied().chain(emoji).chain(built_in.iter().copied()).chain(system.iter().skip(1).copied()) {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Once, after the first window is there
pub fn add() {
    let mut fonts = slint::fontique_012::shared_collection();
    let mut ids = Vec::new();
    for data in ARABIC.into_iter().chain([SIGNS]) {
        for (id, _) in fonts.register_fonts(Blob::new(Arc::new(data)), None) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    if let Some(arabic) = ids.first().copied() {
        fonts.append_fallbacks(FallbackKey::new(Script::from_bytes(*b"Arab"), None), std::iter::once(arabic));
    }
    // signs that belong to no script (؟ « ⅓ ♪), and emoji
    let name = emoji();
    let emoji = if name.is_empty() { None } else { fonts.family_id(&name) };
    for g in [GenericFamily::SystemUi, GenericFamily::SansSerif] {
        let system: Vec<_> = fonts.generic_families(g).collect();
        fonts.set_generic_families(g, order(&system, emoji, &ids).into_iter());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn emoji_before_the_old_fonts() {
        // 1 the system's, 2 an old one, 3 emoji, 8 and 9 built in
        assert_eq!(super::order(&[1, 2, 3], Some(3), &[8, 9]), [1, 3, 8, 9, 2]);
        assert_eq!(super::order(&[1, 2], None, &[8, 9]), [1, 8, 9, 2]);
        assert_eq!(super::order(&[], None, &[8]), [8]);
    }

    // every letter of Kurdish, and the signs of its keyboard, are in a built-in font
    #[test]
    fn letters_are_there() {
        use slint::fontique_012::fontique::{Collection, CollectionOptions};
        let mut c = Collection::new(CollectionOptions { shared: false, system_fonts: false });
        for data in super::ARABIC.into_iter().chain([super::SIGNS]) {
            assert_eq!(c.register_fonts(super::Blob::new(super::Arc::new(data)), None).len(), 1);
        }
        assert!(c.family_id("Noto Naskh Arabic UI").is_some());
        assert_eq!(c.family_by_name("Noto Naskh Arabic UI").unwrap().fonts().len(), 4);
        assert!(c.family_id("Cheip Symbols").is_some());
    }
}
