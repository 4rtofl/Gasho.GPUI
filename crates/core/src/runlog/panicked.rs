// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The line of a panic in a page and on Android, as gasho-log writes it to its files on a computer.

/// Writes where and why the app panicked, for its hook.
#[cfg(any(target_family = "wasm", target_os = "android"))]
pub fn panicked(info: &std::panic::PanicHookInfo) {
    let place = info.location().map_or_else(|| "?".into(), ToString::to_string);
    let payload = info.payload();
    let why = payload.downcast_ref::<&str>().copied();
    let why = why.or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    let why = without_quoted(why.unwrap_or("?"));
    super::write(super::Level::Error, "panic", &format!("panicked at {place}: {why}"));
}

/// Why, without the text that could not be cut where it was asked to: std quotes it, and it may be a conversation's.
fn without_quoted(why: &str) -> &str {
    let of_a_text = ["byte index ", "start byte index ", "end byte index ", "begin "];
    if !of_a_text.iter().any(|start| why.starts_with(start)) {
        return why;
    }
    let quoted = [" of `", " when slicing `"].iter().filter_map(|quote| why.find(quote));
    &why[..quoted.min().unwrap_or(why.len())]
}

#[cfg(test)]
mod tests {
    use super::without_quoted;

    #[test]
    fn a_text_that_was_cut_within_a_letter_is_not_told() {
        let said = "what was said: あ";
        let panicked = std::panic::catch_unwind(|| said[..said.len() - 1].len()).unwrap_err();
        let why = panicked.downcast_ref::<String>().unwrap();
        assert!(why.contains("what was said"), "std still quotes it: {why}");
        assert!(
            !without_quoted(why).contains("what was said"),
            "{}",
            without_quoted(why)
        );
        assert!(without_quoted(why).contains("char boundary"), "{}", without_quoted(why));
        assert_eq!(without_quoted("no such part of `x`"), "no such part of `x`");
    }
}
