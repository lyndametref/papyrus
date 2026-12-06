//! Listing the members of one grouped-record group.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_yaml::{Mapping, Value};

use super::Member;
use crate::backlog::record::{RecordError, markdown_paths, parse_front_matter};
use crate::model::{Config, DocumentType};

/// Loads the members whose identifier is owned by `group_id`, in identifier order.
pub(super) fn load(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
    group_id: &str,
) -> Result<Vec<Member>, RecordError> {
    let base = project_root
        .join(&config.doc_directory)
        .join(&entry.directory);
    let ownership = format!("{group_id}.");
    let mut members = BTreeMap::new();
    for directory in [base.clone(), base.join("archive")] {
        for path in markdown_paths(&directory)? {
            let Some(member) = read_member(&path)? else {
                continue;
            };
            if member.id.starts_with(&ownership) {
                members.entry(member.id.clone()).or_insert(member);
            }
        }
    }
    let mut members: Vec<Member> = members.into_values().collect();
    members.sort_by(|left, right| {
        member_number(&left.id)
            .cmp(&member_number(&right.id))
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(members)
}

fn read_member(path: &Path) -> Result<Option<Member>, RecordError> {
    let text = fs::read_to_string(path)
        .map_err(|error| RecordError::Io(format!("{}: {error}", path.display())))?;
    let Ok((mut mapping, _)) = parse_front_matter::<Mapping>(&text) else {
        return Ok(None);
    };
    let id = take_string(&mut mapping, "id");
    let title = take_string(&mut mapping, "title");
    Ok(id.zip(title).map(|(id, title)| Member { id, title }))
}

fn take_string(mapping: &mut Mapping, key: &str) -> Option<String> {
    match mapping.remove(Value::String(key.to_owned()))? {
        Value::String(text) => Some(text),
        _ => None,
    }
}

fn member_number(id: &str) -> u128 {
    id.rsplit_once('.')
        .and_then(|(_, number)| number.parse().ok())
        .unwrap_or(u128::MAX)
}
