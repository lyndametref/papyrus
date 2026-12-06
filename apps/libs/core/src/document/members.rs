//! Listing the members of one grouped-record group.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_yaml::{Mapping, Value};

use super::Member;
use crate::backlog::record::{RecordError, parse_front_matter, record_paths};
use crate::model::{Config, DocumentType};

/// Loads the members whose identifier is owned by `group_id`, in identifier order.
pub(super) fn load(
    project_root: &Path,
    config: &Config,
    entry: &DocumentType,
    group_id: &str,
) -> Result<Vec<Member>, RecordError> {
    let base = super::record::directory(project_root, config, entry);
    let ownership = format!("{group_id}.");
    let mut members = BTreeMap::new();
    for directory in [base.clone(), base.join("archive")] {
        for path in record_paths(&directory, "md")? {
            let Some(member) = read_member(&path)? else {
                continue;
            };
            if member.id.starts_with(&ownership) {
                members.entry(member.id.clone()).or_insert(member);
            }
        }
    }
    let mut members: Vec<Member> = members.into_values().collect();
    members.sort_by(|left, right| compare_member_ids(&left.id, &right.id));
    Ok(members)
}

/// Orders two dotted member identifiers by member number, then by identifier.
pub(super) fn compare_member_ids(left: &str, right: &str) -> std::cmp::Ordering {
    member_number(left)
        .cmp(&member_number(right))
        .then_with(|| left.cmp(right))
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
