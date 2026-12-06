//! Terminal rendering of a Markdown field value.
//!
//! The renderer removes the Markdown source markers and lays out headings,
//! lists, tables, fenced and indented code, and quotes for a console. When
//! `style` is set it adds ANSI styling; without it the output stays plain text.

mod inline;

/// Renders one Markdown value for the terminal.
pub(crate) fn render(source: &str, style: bool) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    let mut index = 0;
    let mut in_fence = false;
    while index < lines.len() {
        let line = lines[index];
        if in_fence {
            if is_fence(line) {
                in_fence = false;
            } else {
                out.push(style_line(line, "36", style));
            }
            index += 1;
        } else if is_fence(line) {
            in_fence = true;
            index += 1;
        } else if is_indented_code(line) {
            index = render_indented(&lines, index, style, &mut out);
        } else if is_table(&lines, index) {
            index = render_table(&lines, index, style, &mut out);
        } else {
            out.push(render_line(line, style));
            index += 1;
        }
    }
    out.join("\n")
}

/// Renders one line of inline Markdown for the terminal.
pub(crate) fn render_inline(text: &str, style: bool) -> String {
    inline::render(text, style)
}

fn render_line(line: &str, style: bool) -> String {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    if let Some(text) = heading(trimmed) {
        let rendered = inline::render(text, style);
        return format!("{indent}{}", style_text(&rendered, "1", style));
    }
    if let Some(text) = trimmed.strip_prefix('>') {
        return format!("{indent}{}", inline::render(text.trim_start(), style));
    }
    if let Some(text) = list_item(trimmed) {
        return format!("{indent}{}", inline::render(text, style));
    }
    if is_rule(trimmed) {
        return String::new();
    }
    format!("{indent}{}", inline::render(trimmed, style))
}

fn heading(line: &str) -> Option<&str> {
    let level = line
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if (1..=6).contains(&level) {
        let rest = &line[level..];
        return rest.strip_prefix(' ').map(str::trim_start);
    }
    None
}

fn list_item(line: &str) -> Option<&str> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(text) = line.strip_prefix(marker) {
            return Some(text);
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        return rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "));
    }
    None
}

fn is_rule(line: &str) -> bool {
    let mut characters = line.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !matches!(first, '-' | '*' | '_') {
        return false;
    }
    characters.all(|character| character == first)
}

fn is_fence(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

fn render_indented(lines: &[&str], start: usize, style: bool, out: &mut Vec<String>) -> usize {
    let mut index = start;
    while index < lines.len() {
        let line = lines[index];
        if is_indented_code(line) {
            out.push(style_line(strip_code_indent(line), "36", style));
        } else if line.trim().is_empty() {
            out.push(String::new());
        } else {
            break;
        }
        index += 1;
    }
    index
}

fn strip_code_indent(line: &str) -> &str {
    line.strip_prefix("    ")
        .or_else(|| line.strip_prefix('\t'))
        .unwrap_or(line)
}

fn is_table(lines: &[&str], index: usize) -> bool {
    index + 1 < lines.len() && is_table_row(lines[index]) && is_separator(lines[index + 1])
}

fn is_table_row(line: &str) -> bool {
    line.trim().starts_with('|')
}

fn is_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|')
        && trimmed.contains('-')
        && trimmed
            .chars()
            .all(|character| matches!(character, '|' | '-' | ':' | ' '))
}

fn render_table(lines: &[&str], start: usize, style: bool, out: &mut Vec<String>) -> usize {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut index = start;
    while index < lines.len() && is_table_row(lines[index]) {
        if !is_separator(lines[index]) {
            rows.push(
                parse_cells(lines[index])
                    .iter()
                    .map(|cell| inline::render(cell, style))
                    .collect(),
            );
        }
        index += 1;
    }
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![0; columns];
    for row in &rows {
        for (column, cell) in row.iter().enumerate() {
            widths[column] = widths[column].max(visible_width(cell));
        }
    }
    for row in rows {
        let cells: Vec<String> = (0..columns)
            .map(|column| {
                let cell = row.get(column).map_or("", String::as_str);
                let padding = widths[column].saturating_sub(visible_width(cell));
                format!("{cell}{}", " ".repeat(padding))
            })
            .collect();
        out.push(cells.join("  ").trim_end().to_owned());
    }
    index
}

fn parse_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn visible_width(text: &str) -> usize {
    let mut width = 0;
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        if character == '\u{1b}' {
            for next in characters.by_ref() {
                if next == 'm' {
                    break;
                }
            }
        } else {
            width += 1;
        }
    }
    width
}

fn style_line(line: &str, code: &str, style: bool) -> String {
    if style {
        format!("\u{1b}[{code}m{line}\u{1b}[0m")
    } else {
        line.to_owned()
    }
}

fn style_text(text: &str, code: &str, style: bool) -> String {
    if style {
        format!("\u{1b}[{code}m{text}\u{1b}[0m")
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn should_remove_heading_emphasis_and_list_markers() {
        let source =
            "# Heading\n\nA *plain* and **strong** line.\n\n- first\n- second\n\n1. one\n2. two\n";
        let rendered = render(source, false);
        assert!(rendered.contains("Heading"));
        assert!(!rendered.contains('#'));
        assert!(rendered.contains("A plain and strong line."));
        assert!(!rendered.contains('*'));
        assert!(rendered.contains("first"));
        assert!(!rendered.contains("- "));
        assert!(rendered.contains("one"));
        assert!(!rendered.contains("1. "));
    }

    #[test]
    fn should_format_a_table_as_aligned_rows_without_pipes() {
        let source = "| Name | Value |\n| --- | --- |\n| alpha | 1 |\n";
        let rendered = render(source, false);
        assert!(!rendered.contains('|'));
        assert!(!rendered.contains("---"));
        assert!(rendered.contains("alpha"));
        assert!(rendered.contains("Value"));
    }

    #[test]
    fn should_remove_code_fences_and_quote_markers() {
        let source = "```rust\nlet x = 1;\n```\n\n> quoted text\n";
        let rendered = render(source, false);
        assert!(!rendered.contains("```"));
        assert!(rendered.contains("let x = 1;"));
        assert!(!rendered.contains('>'));
        assert!(rendered.contains("quoted text"));
    }

    #[test]
    fn should_remove_the_indentation_from_an_indented_code_block() {
        let source = "    let x = 1;\n    let y = 2;\n";
        let rendered = render(source, false);
        assert!(rendered.contains("let x = 1;"));
        assert!(rendered.contains("let y = 2;"));
        assert!(!rendered.contains("    let"));
    }

    #[test]
    fn should_emit_escape_sequences_only_when_styled() {
        let source = "# Title\n\n**strong**\n";
        assert!(render(source, true).contains('\u{1b}'));
        assert!(!render(source, false).contains('\u{1b}'));
    }

    #[test]
    fn should_emit_no_escape_sequences_without_style_and_keep_every_word() {
        let source = "# Title\n\n*emphasis* **strong** `code`\n\n> quote\n";
        let rendered = render(source, false);
        assert!(!rendered.contains('\u{1b}'));
        for word in ["Title", "emphasis", "strong", "code", "quote"] {
            assert!(rendered.contains(word), "missing {word} in {rendered}");
        }
    }
}
