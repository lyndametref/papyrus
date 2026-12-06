//! Integration tests for offline rendering, persistence, and the shared pages.

// TASK-021: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use common::{
    MOCK_TYPES, Project, WIDGET_TYPES, browser, bundle_project, document, formatted, http_get,
    set_status,
};
use papyrus_browser::serve;

#[test]
fn should_write_no_record_or_configuration_when_rendering() {
    let project = Project::new(&format!("{WIDGET_TYPES}{MOCK_TYPES}"));
    project.write(
        "docs/widgets/WGT-001.md",
        &document("WGT-001", "Access review", "active", "owner: platform\n"),
    );
    project.write(
        "docs/mockups/MCK-001.html",
        &formatted("Checkout flow", "draft"),
    );
    let before = snapshot(project.root());
    let browser = browser(&project);
    for (target, expected) in [
        ("/types/widget/records", 200),
        ("/types/mock/records", 200),
        ("/records/WGT-001", 200),
        ("/records/WGT-999", 404),
        ("/records/MCK-001", 200),
        ("/records/MCK-999", 404),
        ("/records/WGT%0A001", 400),
        ("/records/MCK%0A001", 400),
        ("/assets/app.css", 200),
        ("/missing", 404),
    ] {
        let response = browser.handle(target);
        set_status(&response, expected);
    }
    assert_eq!(snapshot(project.root()), before);
}

#[test]
fn should_write_no_record_or_configuration_when_rendering_a_grouped_list() {
    let project = bundle_project();
    let before = snapshot(project.root());
    let browser = browser(&project);
    for target in [
        "/types/bundle/records",
        "/types/bundle/records?expanded=BND-001",
        "/types/bundle/records?expanded=ghost",
        "/records/BND-001",
        "/records/BND-001.1",
    ] {
        let response = browser.handle(target);
        set_status(&response, 200);
    }
    assert_eq!(snapshot(project.root()), before);
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).expect("the project is readable") {
            let path = entry.expect("the entry is readable").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.insert(path.clone(), fs::read(path).expect("the file is readable"));
            }
        }
    }
    files
}

#[test]
fn should_render_from_local_data_without_an_outbound_url() {
    let project = Project::new(WIDGET_TYPES);
    project.write(
        "docs/widgets/WGT-001.md",
        &document("WGT-001", "Access review", "active", "owner: platform\n"),
    );
    let browser = browser(&project);
    let response = browser.handle("/types/widget/records");
    set_status(&response, 200);
    for absent in ["http://", "https://", "//cdn", "<script"] {
        assert!(
            !response.body.contains(absent),
            "found outbound {absent:?} in the page"
        );
    }
    let css = browser.handle("/assets/app.css");
    set_status(&css, 200);
    assert_eq!(css.content_type, "text/css; charset=utf-8");
}

#[test]
fn should_return_the_shared_not_found_page_for_unknown_routes_and_slugs() {
    let project = Project::new(WIDGET_TYPES);
    let browser = browser(&project);
    let missing_slug = browser.handle("/types/unknown/records");
    let missing_route = browser.handle("/nowhere");
    let missing_asset = browser.handle("/assets/nope.css");
    for response in [&missing_slug, &missing_route, &missing_asset] {
        set_status(response, 404);
    }
    assert_eq!(missing_slug.body, missing_route.body);
    assert_eq!(missing_slug.body, missing_asset.body);
    assert!(missing_route.body.contains("Page not found"));
}

#[test]
fn should_serve_the_list_over_the_local_http_server() {
    let project = Project::new(WIDGET_TYPES);
    project.write(
        "docs/widgets/WGT-001.md",
        &document("WGT-001", "Access review", "active", "owner: platform\n"),
    );
    let browser = browser(&project);
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free loopback port binds");
    let address = listener.local_addr().expect("the listener has an address");
    let (ready, wait) = mpsc::channel();
    thread::spawn(move || {
        ready.send(()).expect("the test waits for the server");
        let _ = serve(listener, browser);
    });
    wait.recv().expect("the server thread starts");
    let response = http_get(address, "/types/widget/records");
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("Access review"), "{response}");
}
