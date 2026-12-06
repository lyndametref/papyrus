//! Pipe-table detection and rendering.

use super::inline;

pub(super) fn starts(lines: &[&str], index: usize) -> bool {
    lines.get(index).is_some_and(|line| line.contains('|'))
        && lines.get(index + 1).is_some_and(|line| separator_row(line))
}

pub(super) fn render(lines: &[&str], start: usize) -> (String, usize) {
    let header = cells_html("th", &split_row(lines[start]));
    let mut body = String::new();
    let mut index = start + 2;
    while index < lines.len() && !lines[index].trim().is_empty() && lines[index].contains('|') {
        let row = cells_html("td", &split_row(lines[index]));
        body.push_str(&format!("<tr>{row}</tr>"));
        index += 1;
    }
    (
        format!("<table><thead><tr>{header}</tr></thead><tbody>{body}</tbody></table>"),
        index,
    )
}

fn separator_row(line: &str) -> bool {
    let cells = split_row(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let trimmed = cell
                .trim()
                .trim_start_matches(':')
                .trim_end_matches(':')
                .trim();
            !trimmed.is_empty() && trimmed.chars().all(|value| value == '-')
        })
}

fn split_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn cells_html(tag: &str, cells: &[String]) -> String {
    cells
        .iter()
        .map(|cell| format!("<{tag}>{}</{tag}>", inline::render(cell)))
        .collect()
}
