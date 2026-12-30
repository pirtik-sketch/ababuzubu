//! Ctrl+B and friends in the composer: puts the formatting marks
//! (`ababuzubu_core::markup`) around the selected text, or takes them off.

use crate::{AppWindow, ui};

pub fn wire(window: &AppWindow) {
    window.on_format_text(|mark, anchor, cursor| {
        let Some(ui) = ui() else { return };
        let text = ui.get_composer_text();
        if let Some((text, cursor)) = toggle(&text, anchor.max(0) as usize, cursor.max(0) as usize, &mark) {
            ui.invoke_insert_picker_text(text.into(), cursor as i32);
        }
    });
}

/// `text` with `mark` toggled around the bytes `a..b`, and where the cursor
/// goes: after the marked text, or between the marks when nothing was selected.
fn toggle(text: &str, a: usize, b: usize, mark: &str) -> Option<(String, usize)> {
    let (from, to) = (a.min(b), a.max(b));
    let (before, selected, after) = (text.get(..from)?, text.get(from..to)?, text.get(to..)?);
    if let (false, Some(before), Some(after)) = (selected.is_empty(), before.strip_suffix(mark), after.strip_prefix(mark)) {
        return Some((format!("{before}{selected}{after}"), before.len() + selected.len()));
    }
    if let Some(plain) = selected.strip_prefix(mark).and_then(|s| s.strip_suffix(mark))
        && !plain.is_empty()
    {
        return Some((format!("{before}{plain}{after}"), before.len() + plain.len()));
    }
    // Marks touch the words: spaces at the ends of the selection stay out.
    let core = selected.trim();
    let lead = selected.len() - selected.trim_start().len();
    let (left, right) = if core.is_empty() { (selected, "") } else { (&selected[..lead], &selected[lead + core.len()..]) };
    let head = format!("{before}{left}{mark}{core}");
    let cursor = if core.is_empty() { head.len() } else { head.len() + mark.len() };
    Some((format!("{head}{mark}{right}{after}"), cursor))
}

#[cfg(test)]
mod tests {
    use super::toggle;

    fn check(text: &str, a: usize, b: usize, mark: &str) -> (String, usize) {
        toggle(text, a, b, mark).unwrap()
    }

    #[test]
    fn wraps_and_unwraps() {
        assert_eq!(check("bir iki", 4, 7, "**"), ("bir **iki**".into(), 11));
        assert_eq!(check("bir iki", 7, 4, "**"), ("bir **iki**".into(), 11));
        assert_eq!(check("bir **iki**", 6, 9, "**"), ("bir iki".into(), 7));
        assert_eq!(check("bir **iki**", 4, 11, "**"), ("bir iki".into(), 7));
    }

    #[test]
    fn nothing_selected_puts_the_cursor_inside() {
        assert_eq!(check("ab", 1, 1, "`"), ("a``b".into(), 2));
        assert_eq!(check("", 0, 0, "~~"), ("~~~~".into(), 2));
    }

    #[test]
    fn spaces_stay_outside() {
        assert_eq!(check("a iki b", 1, 6, "__"), ("a __iki__ b".into(), 9));
    }

    #[test]
    fn offsets_inside_a_letter_are_refused() {
        assert!(toggle("üç", 1, 2, "**").is_none());
        assert!(toggle("ab", 0, 9, "**").is_none());
    }
}
