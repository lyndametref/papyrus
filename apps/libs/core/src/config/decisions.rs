//! Validation of the decision corpus against the configured folder layout.
//!
//! A markdown file under the decision root is managed only when it carries a
//! parseable YAML front matter block with an `id`. A file without front matter,
//! with malformed front matter, or with non-UTF-8 bytes is intentionally left
//! unmanaged and skipped, so unrelated notes in the folder never fail a load.

use std::io;
use std::path::{Path, PathBuf};

use crate::model::Config;
use crate::sanitize;

/// Appends one diagnostic for every managed decision the configuration misplaces.
///
/// # Errors
///
/// Returns the filesystem error when a decision folder or file cannot be read,
/// or a permission error when the decision root resolves outside the project.
pub(super) fn validate(
    config: &Config,
    project_root: &Path,
    diagnostics: &mut Vec<String>,
) -> io::Result<()> {
    if !sanitize::is_valid_relative_directory(&config.decision_directory) {
        return Ok(());
    }
    let canonical_project = std::fs::canonicalize(project_root)?;
    let Some(root) = resolve_decision_root(project_root, &canonical_project, config)? else {
        return Ok(());
    };
    let mut files = Vec::new();
    collect_markdown(&root, &mut files)?;
    files.sort();
    for path in files {
        diagnose_file(config, &root, &canonical_project, &path, diagnostics)?;
    }
    Ok(())
}

/// Appends the misplacement diagnostics, if any, for one managed decision file.
fn diagnose_file(
    config: &Config,
    root: &Path,
    canonical_project: &Path,
    path: &Path,
    diagnostics: &mut Vec<String>,
) -> io::Result<()> {
    let Some(identifier) = read_identifier(path)? else {
        return Ok(());
    };
    let Some((slug, directory)) = decision_type(config, &identifier) else {
        diagnostics.push(format!(
            "{}: identifier {identifier} matches no configured decision type",
            relative_location(canonical_project, path)
        ));
        return Ok(());
    };
    let (allowed, target) = expected_location(config, slug, directory);
    let parent = path
        .strip_prefix(root)
        .ok()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new(""));
    if !allowed.iter().any(|folder| folder == parent) {
        diagnostics.push(format!(
            "{}: decision {identifier} must be stored in {target}",
            relative_location(canonical_project, path)
        ));
    }
    Ok(())
}

/// Resolves the decision root and confines it to the canonical project root.
///
/// A missing root yields an empty corpus. An existing root, or the nearest
/// existing ancestor of a missing one, is canonicalized so a symbolic link
/// cannot make the loader scan outside the project.
fn resolve_decision_root(
    project_root: &Path,
    canonical_project: &Path,
    config: &Config,
) -> io::Result<Option<PathBuf>> {
    let root = project_root.join(&config.decision_directory);
    let resolved = resolve_existing_ancestor(&root)?;
    if !resolved.starts_with(canonical_project) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} resolves outside the project directory", root.display()),
        ));
    }
    if !root.exists() {
        return Ok(None);
    }
    Ok(Some(resolved))
}

/// Canonicalizes the path or its nearest existing ancestor.
fn resolve_existing_ancestor(path: &Path) -> io::Result<PathBuf> {
    let mut current = path;
    loop {
        match std::fs::canonicalize(current) {
            Ok(resolved) => return Ok(resolved),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                current = current.parent().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "no existing ancestor")
                })?;
            }
            Err(error) => return Err(error),
        }
    }
}

#[derive(serde::Deserialize)]
struct FrontMatter {
    id: Option<String>,
}

fn collect_markdown(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in read_directory(directory)? {
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_markdown(&path, files)?;
        } else if file_type.is_file() && is_markdown(&path) {
            files.push(path);
        }
    }
    Ok(())
}

fn read_directory(directory: &Path) -> io::Result<Vec<std::fs::DirEntry>> {
    match std::fs::read_dir(directory) {
        Ok(entries) => entries.collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
}

/// Reads the managed identifier from a decision file's front matter.
///
/// Non-UTF-8 content, absent front matter, and unparsable front matter are
/// intentionally unmanaged: they yield `None` rather than a diagnostic.
fn read_identifier(path: &Path) -> io::Result<Option<String>> {
    let bytes = std::fs::read(path)?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    Ok(front_matter(&text).and_then(|front| front.id))
}

/// Parses a leading `---` YAML block, or `None` when it is absent or unparsable.
fn front_matter(text: &str) -> Option<FrontMatter> {
    let mut lines = text.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut block = String::new();
    for line in lines {
        if line == "---" {
            return serde_yaml::from_str(&block).ok();
        }
        block.push_str(line);
        block.push('\n');
    }
    None
}

fn decision_type<'a>(config: &'a Config, identifier: &str) -> Option<(&'a str, &'a str)> {
    config.decision_types.iter().find_map(|(slug, entry)| {
        identifier
            .strip_prefix(&entry.prefix)
            .is_some_and(|rest| rest.starts_with('-'))
            .then_some((slug.as_str(), entry.directory.as_str()))
    })
}

fn expected_location(config: &Config, slug: &str, directory: &str) -> (Vec<PathBuf>, String) {
    let (active, target) = if config.decision_types.len() == 1 {
        (PathBuf::new(), "the decision root".to_owned())
    } else {
        (
            PathBuf::from(directory),
            format!("decision_types.{slug}.directory {directory}"),
        )
    };
    let archived = active.join("archive");
    (vec![active, archived], target)
}

fn relative_location(project_root: &Path, path: &Path) -> String {
    path.strip_prefix(project_root)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::validate;
    use crate::model::{Config, DecisionType};
    use crate::test_support::{TestDir, seed_config, write_decision};

    fn add_type(config: &mut Config, slug: &str, prefix: &str, directory: &str) {
        config.decision_types.insert(
            slug.to_owned(),
            DecisionType {
                prefix: prefix.to_owned(),
                directory: directory.to_owned(),
                unknown: serde_yaml::Mapping::new(),
            },
        );
    }

    fn diagnose(config: &Config, dir: &TestDir) -> Vec<String> {
        let mut diagnostics = Vec::new();
        validate(config, dir.path(), &mut diagnostics).expect("corpus reads");
        diagnostics
    }

    fn assert_diagnostic_contains(diagnostics: &[String], needle: &str) {
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.contains(needle)),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn should_accept_a_decision_at_the_root_when_one_type_is_configured() {
        let dir = TestDir::new();
        let mut config = seed_config();
        config.decision_types.shift_remove("bdr");
        write_decision(&dir, "decisions/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn should_reject_a_decision_in_a_subfolder_when_one_type_is_configured() {
        let dir = TestDir::new();
        let mut config = seed_config();
        config.decision_types.shift_remove("bdr");
        write_decision(&dir, "decisions/nested/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "decision root");
    }

    #[test]
    fn should_accept_decisions_in_their_type_directories_when_several_types_are_configured() {
        let dir = TestDir::new();
        let config = seed_config();
        write_decision(&dir, "decisions/adr/ADR-001-test.md", "ADR-001");
        write_decision(&dir, "decisions/bdr/BDR-001-test.md", "BDR-001");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn should_reject_a_decision_at_the_root_when_several_types_are_configured() {
        let dir = TestDir::new();
        let config = seed_config();
        write_decision(&dir, "decisions/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "decision_types.adr.directory");
    }

    #[test]
    fn should_reject_a_decision_in_another_type_directory() {
        let dir = TestDir::new();
        let config = seed_config();
        write_decision(&dir, "decisions/bdr/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "decision_types.adr.directory");
    }

    #[test]
    fn should_accept_an_archived_decision_in_the_root_archive_when_one_type_is_configured() {
        let dir = TestDir::new();
        let mut config = seed_config();
        config.decision_types.shift_remove("bdr");
        write_decision(&dir, "decisions/archive/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn should_accept_an_archived_decision_in_its_type_archive_when_several_types_are_configured() {
        let dir = TestDir::new();
        let config = seed_config();
        write_decision(&dir, "decisions/adr/archive/ADR-001-test.md", "ADR-001");
        write_decision(&dir, "decisions/bdr/archive/BDR-001-test.md", "BDR-001");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn should_reject_an_archived_decision_in_another_type_archive() {
        let dir = TestDir::new();
        let config = seed_config();
        write_decision(&dir, "decisions/bdr/archive/ADR-001-test.md", "ADR-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "decision_types.adr.directory");
    }

    #[test]
    fn should_reject_a_decision_whose_prefix_matches_no_configured_type() {
        let dir = TestDir::new();
        let mut config = seed_config();
        config.decision_types.shift_remove("bdr");
        write_decision(&dir, "decisions/UNK-001-test.md", "UNK-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "matches no configured decision type");
    }

    #[test]
    fn should_reject_removing_a_type_that_still_has_decisions() {
        let dir = TestDir::new();
        let mut config = seed_config();
        add_type(&mut config, "dtest", "DTS", "dtest");
        config.decision_types.shift_remove("bdr");
        write_decision(&dir, "decisions/adr/ADR-001-test.md", "ADR-001");
        write_decision(&dir, "decisions/bdr/BDR-001-test.md", "BDR-001");
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "BDR-001");
    }

    #[test]
    fn should_accept_removing_an_empty_type_and_adding_a_type() {
        let dir = TestDir::new();
        let mut config = seed_config();
        add_type(&mut config, "dtest", "DTS", "dtest");
        write_decision(&dir, "decisions/adr/ADR-001-test.md", "ADR-001");
        write_decision(&dir, "decisions/bdr/BDR-001-test.md", "BDR-001");
        assert!(diagnose(&config, &dir).is_empty());
        config.decision_types.shift_remove("dtest");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn should_accept_a_missing_decision_root_as_an_empty_corpus() {
        let dir = TestDir::new();
        let config = seed_config();
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[cfg(unix)]
    #[test]
    fn should_reject_a_decision_root_symlink_that_escapes_the_project() {
        let dir = TestDir::new();
        let outside = TestDir::new();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("decisions"))
            .expect("decision root symlink is created");
        let config = seed_config();
        let mut diagnostics = Vec::new();
        let error = validate(&config, dir.path(), &mut diagnostics)
            .expect_err("escaping decision root is rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn should_reject_a_decision_root_behind_an_escaping_ancestor_symlink() {
        let dir = TestDir::new();
        let outside = TestDir::new();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("linked"))
            .expect("ancestor symlink is created");
        let mut config = seed_config();
        config.decision_directory = "linked/decisions/".to_owned();
        let mut diagnostics = Vec::new();
        let error = validate(&config, dir.path(), &mut diagnostics)
            .expect_err("escaping ancestor symlink is rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn should_reject_changing_the_prefix_of_a_type_that_still_has_decisions() {
        let dir = TestDir::new();
        let mut config = seed_config();
        write_decision(&dir, "decisions/adr/ADR-001-test.md", "ADR-001");
        write_decision(&dir, "decisions/bdr/BDR-001-test.md", "BDR-001");
        config
            .decision_types
            .get_mut("adr")
            .expect("Seed declares adr")
            .prefix = "ARC".to_owned();
        let diagnostics = diagnose(&config, &dir);
        assert_diagnostic_contains(&diagnostics, "ADR-001");
    }

    #[test]
    fn should_ignore_markdown_that_carries_no_managed_identifier() {
        let dir = TestDir::new();
        let mut config = seed_config();
        config.decision_types.shift_remove("bdr");
        let path = dir.path().join("decisions/notes.md");
        fs::create_dir_all(path.parent().expect("path has a parent"))
            .expect("decision folder is created");
        fs::write(path, "# Notes\n").expect("note is written");
        let diagnostics = diagnose(&config, &dir);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
}
