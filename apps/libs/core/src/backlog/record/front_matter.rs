//! Splitting and decoding the YAML front matter of a backlog record.

use serde::de::DeserializeOwned;

use super::RecordError;

/// Parses one record's front matter and returns it with the remaining body.
pub(crate) fn parse<T: DeserializeOwned>(text: &str) -> Result<(T, &str), RecordError> {
    let (yaml, body) = split(text)?;
    let front = serde_yaml::from_str(&quote_at_scalars(yaml))
        .map_err(|error| RecordError::Parse(format!("front matter: {error}")))?;
    Ok((front, body))
}

fn split(text: &str) -> Result<(&str, &str), RecordError> {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else {
        return Err(RecordError::Parse("record is empty".to_owned()));
    };
    if super::line_without_eol(first) != "---" {
        return Err(RecordError::Parse(
            "record does not start with a front-matter block".to_owned(),
        ));
    }
    let mut offset = first.len();
    let start = offset;
    for line in lines {
        if super::line_without_eol(line) == "---" {
            return Ok((&text[start..offset], &text[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err(RecordError::Parse(
        "front-matter block is not closed".to_owned(),
    ))
}

/// Quotes a list item whose scalar begins with the YAML-reserved `@` indicator.
fn quote_at_scalars(yaml: &str) -> String {
    yaml.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let indent = &line[..line.len() - trimmed.len()];
            match trimmed.strip_prefix("- @") {
                Some(rest) => format!("{indent}- \"@{rest}\""),
                None => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
