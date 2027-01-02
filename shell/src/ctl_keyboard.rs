//! What the on-screen keyboard needs to know of the text it types into.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backspace_takes_a_whole_emoji() {
        for (t, n) in [("", 1), ("ciao", 1), ("ciao 🍕", 1), ("ciao❤️", 2), ("☺️", 2), ("👍🏽", 2), ("🇮🇹", 2), ("🇮🇹🇮🇹", 2), ("1️⃣", 3), ("🏴\u{200d}☠️", 4), ("👨‍👩‍👧", 5), ("سڵاو", 1), ("سڵاو❤️", 2), ("ه\u{200d}", 1), ("ه\u{200c}", 1), ("e\u{301}", 1)] {
            assert_eq!(behind(t), n, "{t}");
        }
    }
}
