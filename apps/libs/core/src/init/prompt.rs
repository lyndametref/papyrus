//! Canonical prefix and folder prompts that follow the record-type checklist.

mod value;

use std::collections::HashSet;
use std::io::{self, BufRead, Write};

use crate::model::Config;

use self::value::{Rule, ask};

/// Reads the prefix, folder, and shared-root overrides from the terminal.
///
/// # Errors
///
/// Returns [`io::Error`] when the prompt cannot be written or input cannot be
/// read.
pub fn run<R: BufRead, W: Write>(
    config: &mut Config,
    reader: &mut R,
    out: &mut W,
) -> Result<(), io::Error> {
    let mut prefixes = HashSet::new();
    let mut folders = HashSet::new();
    prompt_backlog(config, reader, out, &mut prefixes)?;
    prompt_decisions(config, reader, out, &mut prefixes, &mut folders)?;
    prompt_documents(config, reader, out, &mut prefixes, &mut folders)?;
    prompt_roots(config, reader, out, &mut folders)
}

fn prompt_backlog<R: BufRead, W: Write>(
    config: &mut Config,
    reader: &mut R,
    out: &mut W,
    prefixes: &mut HashSet<String>,
) -> io::Result<()> {
    let default = config.task_prefix.clone();
    config.task_prefix = ask(reader, out, "Task prefix", &default, Rule::Prefix, prefixes)?;
    let default = config.milestone_prefix.clone();
    config.milestone_prefix = ask(
        reader,
        out,
        "Milestone prefix",
        &default,
        Rule::Prefix,
        prefixes,
    )?;
    let default = config.release_prefix.clone();
    config.release_prefix = ask(
        reader,
        out,
        "Release prefix",
        &default,
        Rule::Prefix,
        prefixes,
    )?;
    Ok(())
}

fn prompt_decisions<R: BufRead, W: Write>(
    config: &mut Config,
    reader: &mut R,
    out: &mut W,
    prefixes: &mut HashSet<String>,
    folders: &mut HashSet<String>,
) -> io::Result<()> {
    let entries = config
        .decision_types
        .iter_mut()
        .map(|(slug, entry)| (slug.as_str(), &mut entry.prefix, &mut entry.directory));
    prompt_entries(entries, reader, out, prefixes, folders)
}

fn prompt_documents<R: BufRead, W: Write>(
    config: &mut Config,
    reader: &mut R,
    out: &mut W,
    prefixes: &mut HashSet<String>,
    folders: &mut HashSet<String>,
) -> io::Result<()> {
    let entries = config
        .document_types
        .iter_mut()
        .map(|(slug, entry)| (slug.as_str(), &mut entry.prefix, &mut entry.directory));
    prompt_entries(entries, reader, out, prefixes, folders)
}

fn prompt_entries<'a, I, R, W>(
    entries: I,
    reader: &mut R,
    out: &mut W,
    prefixes: &mut HashSet<String>,
    folders: &mut HashSet<String>,
) -> io::Result<()>
where
    I: IntoIterator<Item = (&'a str, &'a mut String, &'a mut String)>,
    R: BufRead,
    W: Write,
{
    for (slug, prefix, directory) in entries {
        let (answered_prefix, answered_directory) =
            ask_entry(reader, out, slug, prefix, directory, prefixes, folders)?;
        *prefix = answered_prefix;
        *directory = answered_directory;
    }
    Ok(())
}

fn ask_entry<R: BufRead, W: Write>(
    reader: &mut R,
    out: &mut W,
    slug: &str,
    prefix: &str,
    directory: &str,
    prefixes: &mut HashSet<String>,
    folders: &mut HashSet<String>,
) -> io::Result<(String, String)> {
    let prefix = ask(
        reader,
        out,
        &format!("Prefix for {slug}"),
        prefix,
        Rule::Prefix,
        prefixes,
    )?;
    let directory = ask(
        reader,
        out,
        &format!("Folder for {slug}"),
        directory,
        Rule::Folder,
        folders,
    )?;
    Ok((prefix, directory))
}

fn prompt_roots<R: BufRead, W: Write>(
    config: &mut Config,
    reader: &mut R,
    out: &mut W,
    folders: &mut HashSet<String>,
) -> io::Result<()> {
    let default = config.backlog_directory.clone();
    config.backlog_directory = ask(
        reader,
        out,
        "Backlog directory",
        &default,
        Rule::Folder,
        folders,
    )?;
    let default = config.decision_directory.clone();
    config.decision_directory = ask(
        reader,
        out,
        "Decision directory",
        &default,
        Rule::Folder,
        folders,
    )?;
    let default = config.doc_directory.clone();
    config.doc_directory = ask(
        reader,
        out,
        "Document directory",
        &default,
        Rule::Folder,
        folders,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::run;
    use crate::init::selection::InitSelection;
    use crate::test_support::seed_config;

    fn selected_config() -> crate::model::Config {
        let mut config = seed_config();
        let mut selection = InitSelection::none();
        selection.insert_decision("adr".to_owned());
        selection.insert_document("audit".to_owned());
        selection.insert_document("tech-spec".to_owned());
        selection.retain(&mut config);
        config
    }

    fn assert_seed_defaults(config: &crate::model::Config) {
        assert_eq!(config.task_prefix, "TASK");
        assert_eq!(config.milestone_prefix, "MS");
        assert_eq!(config.release_prefix, "REL");
        assert_eq!(config.decision_types["adr"].prefix, "ADR");
        assert_eq!(config.decision_types["adr"].directory, "adr");
        assert_eq!(config.document_types["audit"].prefix, "AUD");
        assert_eq!(config.document_types["audit"].directory, "audits/");
        assert_eq!(config.document_types["tech-spec"].prefix, "TECH");
        assert_eq!(config.document_types["tech-spec"].directory, "specs/");
        assert_eq!(config.backlog_directory, "backlog/");
        assert_eq!(config.decision_directory, "decisions/");
        assert_eq!(config.doc_directory, "docs/");
    }

    fn assert_default_prompt_labels(out: &str) {
        assert!(out.contains("Task prefix [TASK]: "), "output: {out}");
        assert!(out.contains("Prefix for adr [ADR]: "), "output: {out}");
        assert!(
            out.contains("Folder for audit [audits/]: "),
            "output: {out}"
        );
        assert!(
            out.contains("Backlog directory [backlog/]: "),
            "output: {out}"
        );
    }

    #[test]
    fn should_accept_every_seed_default_when_input_is_empty() {
        let mut config = selected_config();
        let mut reader = Cursor::new(vec![b'\n'; 12]);
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_seed_defaults(&config);
        assert_default_prompt_labels(&String::from_utf8(out).expect("prompts are UTF-8"));
    }

    #[test]
    fn should_replace_seed_values_with_typed_answers() {
        let mut config = selected_config();
        let input = concat!(
            "WORK\n",
            "MILE\n",
            "SHIP\n",
            "ARC\n",
            "architecture\n",
            "CHK\n",
            "checks/\n",
            "SPEC\n",
            "spec/\n",
            "work/\n",
            "decisions/\n",
            "documentation/\n",
        );
        let mut reader = Cursor::new(input.as_bytes().to_vec());
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_eq!(config.task_prefix, "WORK");
        assert_eq!(config.milestone_prefix, "MILE");
        assert_eq!(config.release_prefix, "SHIP");
        assert_eq!(config.decision_types["adr"].prefix, "ARC");
        assert_eq!(config.decision_types["adr"].directory, "architecture");
        assert_eq!(config.document_types["audit"].prefix, "CHK");
        assert_eq!(config.document_types["audit"].directory, "checks/");
        assert_eq!(config.document_types["tech-spec"].prefix, "SPEC");
        assert_eq!(config.document_types["tech-spec"].directory, "spec/");
        assert_eq!(config.backlog_directory, "work/");
        assert_eq!(config.decision_directory, "decisions/");
        assert_eq!(config.doc_directory, "documentation/");
    }

    #[test]
    fn should_reject_an_invalid_prefix_and_reprompt_with_the_default_hint() {
        let mut config = selected_config();
        let input = format!("bad prefix\nGOOD\n{}", "\n".repeat(11));
        let mut reader = Cursor::new(input.into_bytes());
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_eq!(config.task_prefix, "GOOD");
        let out = String::from_utf8(out).expect("prompts are UTF-8");
        assert!(out.contains("default is TASK"), "output: {out}");
    }

    #[test]
    fn should_reject_an_invalid_folder_and_reprompt_with_the_default_hint() {
        let mut config = selected_config();
        let input = format!("\n\n\n\n../escape\nsafe/\n{}", "\n".repeat(7));
        let mut reader = Cursor::new(input.into_bytes());
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_eq!(config.decision_types["adr"].directory, "safe/");
        let out = String::from_utf8(out).expect("prompts are UTF-8");
        assert!(out.contains("default is adr"), "output: {out}");
    }

    #[test]
    fn should_reject_a_duplicate_prefix_and_reprompt() {
        let mut config = selected_config();
        let input = format!("DUP\nDUP\nMILE\n{}", "\n".repeat(10));
        let mut reader = Cursor::new(input.into_bytes());
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_eq!(config.task_prefix, "DUP");
        assert_eq!(config.milestone_prefix, "MILE");
        let out = String::from_utf8(out).expect("prompts are UTF-8");
        assert!(out.contains("duplicate prefix"), "output: {out}");
    }

    #[test]
    fn should_reject_a_duplicate_folder_and_reprompt() {
        let mut config = selected_config();
        let input = format!(
            "{}same/\n\nsame/\nother/\n{}",
            "\n".repeat(4),
            "\n".repeat(5)
        );
        let mut reader = Cursor::new(input.into_bytes());
        let mut out = Vec::new();
        run(&mut config, &mut reader, &mut out).expect("memory streams cannot fail");
        assert_eq!(config.decision_types["adr"].directory, "same/");
        assert_eq!(config.document_types["audit"].directory, "other/");
        let out = String::from_utf8(out).expect("prompts are UTF-8");
        assert!(out.contains("duplicate folder"), "output: {out}");
    }

    #[test]
    fn should_report_end_of_input_instead_of_accepting_defaults() {
        let mut config = selected_config();
        let mut reader = Cursor::new(Vec::new());
        let mut out = Vec::new();
        let error = run(&mut config, &mut reader, &mut out).expect_err("input must end");
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        assert_eq!(config.task_prefix, "TASK");
    }
}
