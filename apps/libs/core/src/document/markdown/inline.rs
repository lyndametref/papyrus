//! Inline Markdown rendering: code spans, strong text, and emphasis.

/// Renders one line of inline Markdown.
pub(super) fn render(text: &str, style: bool) -> String {
    let mut result = replace_pairs(text, "`", "`", "36", style);
    result = replace_pairs(&result, "**", "**", "1", style);
    result = replace_pairs(&result, "__", "__", "1", style);
    result = replace_pairs(&result, "*", "*", "3", style);
    replace_pairs(&result, "_", "_", "3", style)
}

fn replace_pairs(input: &str, marker: &str, close: &str, code: &str, style: bool) -> String {
    let mut out = String::new();
    let mut rest = input;
    loop {
        let Some(start) = find_opening(rest, marker) else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..start]);
        let after = &rest[start + marker.len()..];
        let Some(end) = find_closing(after, close) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = &after[..end];
        if style {
            out.push_str(&format!("\u{1b}[{code}m{inner}\u{1b}[0m"));
        } else {
            out.push_str(inner);
        }
        rest = &after[end + close.len()..];
    }
}

fn find_opening(input: &str, marker: &str) -> Option<usize> {
    if marker == "`" {
        return input.find(marker);
    }
    let mut from = 0;
    while let Some(offset) = input[from..].find(marker) {
        let start = from + offset;
        let before = input[..start].chars().next_back();
        let after = input[start + marker.len()..].chars().next();
        let before_ok = before.is_none_or(|character| !character.is_alphanumeric());
        let after_ok = after.is_some_and(|character| !character.is_whitespace());
        if before_ok && after_ok {
            return Some(start);
        }
        from = start + marker.len();
    }
    None
}

fn find_closing(input: &str, marker: &str) -> Option<usize> {
    if marker == "`" {
        return input.find(marker);
    }
    let mut from = 0;
    while let Some(offset) = input[from..].find(marker) {
        let start = from + offset;
        let before = input[..start].chars().next_back();
        let after = input[start + marker.len()..].chars().next();
        let before_ok = before.is_some_and(|character| !character.is_whitespace());
        let after_ok = after.is_none_or(|character| !character.is_alphanumeric());
        if before_ok && after_ok {
            return Some(start);
        }
        from = start + marker.len();
    }
    None
}
