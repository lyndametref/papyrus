//! Shared fixture and assertion helpers for the browser integration tests.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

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
        - key: summary
          heading: Summary
          kind: multiline
    member:
      fields:
        - key: notes
          heading: Notes
          kind: multiline
";

pub const PAGE_TYPES: &str = "  widget:
    prefix: WGT
    directory: widgets/
    fields:
      - key: summary
        heading: Summary
        kind: multiline
        required: true
      - key: notes
        heading: Notes
        kind: multiline
      - key: owner
        kind: text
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
    document_with(id, title, status, &["REQ-001"], "", extra)
}

pub fn document_with(
    id: &str,
    title: &str,
    status: &str,
    references: &[&str],
    body: &str,
    extra: &str,
) -> String {
    let mut front =
        format!("---\nid: {id}\ntitle: {title}\nstatus: {status}\nlabels:\n  - alpha\n");
    if !references.is_empty() {
        front.push_str("references:\n");
        for reference in references {
            front.push_str(&format!("  - {reference}\n"));
        }
    }
    front.push_str(extra);
    front.push_str("---\n");
    front.push_str(body);
    front
}

/// Sends one sequential HTTP request to a loopback server and returns the
/// complete response text.
pub fn http_get(address: SocketAddr, target: &str) -> String {
    let mut stream = TcpStream::connect(address).expect("the loopback server accepts");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a read timeout is set");
    stream
        .write_all(format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
        .expect("the request is written");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("the response is read");
    response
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

/// Asserts the shared validation outcome for an invalid identifier.
pub fn assert_identifier_rejected(response: &Response) {
    set_status(response, 400);
    assert!(
        response.body.contains("The identifier is invalid"),
        "{}",
        response.body
    );
    assert!(
        response
            .body
            .contains("must not contain control characters"),
        "{}",
        response.body
    );
    assert!(
        !response.body.contains("Page not found"),
        "{}",
        response.body
    );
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

const BUNDLE_RECORDS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "docs/bundles/BND-001.md",
        "BND-001",
        "First bundle",
        "\n## Summary\n\nA group summary.\n",
        "owner: platform\n",
    ),
    (
        "docs/bundles/BND-001.1.md",
        "BND-001.1",
        "First member",
        "\n## Notes\n\nMember notes.\n",
        "group: BND-001\nowner: platform\n",
    ),
    (
        "docs/bundles/BND-001.2.md",
        "BND-001.2",
        "Second member",
        "\n## Notes\n\nMember notes.\n",
        "group: BND-001\nowner: platform\n",
    ),
    (
        "docs/bundles/BND-002.md",
        "BND-002",
        "Second bundle",
        "",
        "owner: platform\n",
    ),
    (
        "docs/bundles/BND-002.1.md",
        "BND-002.1",
        "Only member",
        "\n## Notes\n\nMember notes.\n",
        "group: BND-002\nowner: platform\n",
    ),
];

pub fn bundle_project() -> Project {
    let project = Project::new(BUNDLE_TYPES);
    for (relative, id, title, body, extra) in BUNDLE_RECORDS {
        project.write(
            relative,
            &document_with(id, title, "active", &["REQ-001"], body, extra),
        );
    }
    project
}
