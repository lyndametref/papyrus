//! Shared fixture and assertion helpers for the browser integration tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use papyrus_browser::{Browser, Response};
use papyrus_core::config::{LoadMode, load};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub const WIDGET_TYPES: &str = "  widget:
    prefix: WGT
    directory: widgets/
    statuses:
      - name: review
        verb: review
      - name: final
        verb: final
    slots:
      - owner
      - reviewer
    fields:
      - key: owner
        kind: text
      - key: reviewer
        kind: text
";

pub const NOTES_TYPES: &str = "  notes:
    prefix: NTE
    directory: notes/
    fields:
      - key: summary
        heading: Summary
        kind: multiline
";

pub const RECIPES_TYPES: &str = "  recipes:
    prefix: RCP
    directory: recipes/
";

pub const MOCK_TYPES: &str = "  mock:
    model: formatted-record
    prefix: MCK
    directory: mockups/
    fields: []
";

pub const BUNDLE_TYPES: &str = "  bundle:
    model: grouped-record
    prefix: BND
    directory: bundles/
    slots: [owner]
    group:
      fields:
        - key: owner
          kind: text
    member:
      fields:
        - key: notes
          heading: Notes
          kind: multiline
";

/// A unique temporary project removed when dropped.
pub struct Project {
    root: PathBuf,
}

impl Project {
    pub fn new(document_types: &str) -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("papyrus-browser-{}-{id}", process::id()));
        fs::create_dir_all(&root).expect("test project is created");
        fs::write(
            root.join("papyrus.config.yml"),
            format!(
                "project_name: demo\nbacklog_directory: backlog/\ndecision_directory: decisions/\ndoc_directory: docs/\ndocument_types:\n{document_types}"
            ),
        )
        .expect("configuration is written");
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config(&self) -> PathBuf {
        self.root.join("papyrus.config.yml")
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("fixture has a parent"))
            .expect("fixture folder is created");
        fs::write(path, contents).expect("fixture file is written");
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn browser(project: &Project) -> Browser {
    let loaded = load(project.root(), &project.config(), LoadMode::Strict)
        .expect("the test configuration loads");
    Browser::new(project.root(), loaded.effective())
}

pub fn document(id: &str, title: &str, status: &str, extra: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: {status}\nlabels:\n  - alpha\nreferences:\n  - REQ-001\n{extra}---\n"
    )
}

pub fn formatted(title: &str, status: &str) -> String {
    let mut html = String::from("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str(&format!("<title>{title}</title>\n"));
    html.push_str("<!--\nstatus: ");
    html.push_str(status);
    html.push_str("\nreferences:\n  - TASK-001\n-->\n");
    html.push_str("</head>\n<body><main>Artifact</main></body>\n</html>\n");
    html
}

pub fn row<'a>(body: &'a str, id: &str) -> &'a str {
    let marker = format!("data-id=\"{id}\"");
    let found = body
        .find(&marker)
        .unwrap_or_else(|| panic!("missing row {id} in {body}"));
    let start = body[..found].rfind("<tr ").unwrap_or(found);
    let rest = &body[start..];
    let end = rest.find("</tr>").expect("the row closes") + "</tr>".len();
    &rest[..end]
}

pub fn assert_ordered(body: &str, fragments: &[&str]) {
    let mut last = 0;
    for fragment in fragments {
        let found = body[last..]
            .find(fragment)
            .unwrap_or_else(|| panic!("missing {fragment:?} after byte {last} in {body}"));
        last += found + fragment.len();
    }
}

pub fn set_status(response: &Response, expected: u16) {
    assert_eq!(response.status, expected, "body: {}", response.body);
}

pub fn widget_project() -> Project {
    let project = Project::new(WIDGET_TYPES);
    project.write(
        "docs/widgets/WGT-001.md",
        &document(
            "WGT-001",
            "Access review",
            "review",
            "owner: platform\nreviewer: ada\n",
        ),
    );
    project.write(
        "docs/widgets/WGT-002.md",
        &document("WGT-002", "Final check", "final", "owner: web\n"),
    );
    project.write(
        "docs/widgets/archive/WGT-003.md",
        &document("WGT-003", "Archived", "active", "owner: nobody\n"),
    );
    project
}

pub fn bundle_project() -> Project {
    let project = Project::new(BUNDLE_TYPES);
    for (relative, id, title, extra) in [
        (
            "docs/bundles/BND-001.md",
            "BND-001",
            "First bundle",
            "owner: platform\n",
        ),
        (
            "docs/bundles/BND-001.1.md",
            "BND-001.1",
            "First member",
            "group: BND-001\nowner: platform\n",
        ),
        (
            "docs/bundles/BND-001.2.md",
            "BND-001.2",
            "Second member",
            "group: BND-001\nowner: platform\n",
        ),
        (
            "docs/bundles/BND-002.md",
            "BND-002",
            "Second bundle",
            "owner: platform\n",
        ),
        (
            "docs/bundles/BND-002.1.md",
            "BND-002.1",
            "Only member",
            "group: BND-002\nowner: platform\n",
        ),
    ] {
        project.write(relative, &document(id, title, "active", extra));
    }
    project
}
