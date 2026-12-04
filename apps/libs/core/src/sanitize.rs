//! The single sanitization contract for user-supplied values.

/// Rejects a value that cannot be a project name.
///
/// A name keeps prose characters, including spaces, colons, and quotes, but
/// rejects empty values, control characters, path separators, and traversal
/// segments.
///
/// # Errors
///
/// Returns a reason when the value is not a valid project name.
pub fn validate_name(value: &str) -> Result<(), &'static str> {
    if value.trim().is_empty() {
        return Err("must not be empty");
    }
    if value.chars().any(char::is_control) {
        return Err("must not contain control characters");
    }
    if value.contains('/') || value.contains('\\') {
        return Err("must not contain path separators");
    }
    if value == "." || value == ".." {
        return Err("must not be a traversal segment");
    }
    Ok(())
}

/// Returns whether a value is a relative directory inside the project.
#[must_use]
pub fn is_valid_relative_directory(value: &str) -> bool {
    if value.is_empty() || value.contains('\\') || value.chars().any(char::is_control) {
        return false;
    }
    let path = std::path::Path::new(value);
    !path.is_absolute()
        && path
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::{is_valid_relative_directory, validate_name};

    #[test]
    fn should_accept_a_prose_project_name() {
        assert!(validate_name("My: project").is_ok());
    }

    #[test]
    fn should_reject_an_empty_project_name() {
        assert!(validate_name("").is_err());
        assert!(validate_name("   ").is_err());
    }

    #[test]
    fn should_reject_a_supplied_path_with_a_control_character() {
        assert!(!is_valid_relative_directory("docs\nbad"));
        assert!(!is_valid_relative_directory("docs\tbad"));
    }

    #[test]
    fn should_reject_a_project_name_with_a_path_separator() {
        assert!(validate_name("a/b").is_err());
        assert!(validate_name("a\\b").is_err());
    }

    #[test]
    fn should_reject_a_project_name_with_a_control_character() {
        assert!(validate_name("a\nb").is_err());
    }

    #[test]
    fn should_accept_a_relative_directory() {
        assert!(is_valid_relative_directory("requirements/business/"));
        assert!(is_valid_relative_directory("adr"));
    }

    #[test]
    fn should_reject_an_absolute_or_traversing_directory() {
        assert!(!is_valid_relative_directory("/tmp"));
        assert!(!is_valid_relative_directory("../escape"));
        assert!(!is_valid_relative_directory("."));
    }
}
