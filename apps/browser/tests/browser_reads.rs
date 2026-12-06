//! Instrumented read-count assertions for the browser document list path.

// TASK-029: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use common::{browser, bundle_project, row, set_status, widget_project};
use papyrus_core::test_instrumentation::{counts, reset};

#[test]
fn should_read_each_active_record_once_and_scan_no_archive_when_listing() {
    assert_grouped_list_reads();
    assert_simple_list_reads();
    assert_detail_still_loads_members();
}

fn assert_grouped_list_reads() {
    let project = bundle_project();
    let server = browser(&project);
    reset();
    let response = server.handle("/types/bundle/records");
    set_status(&response, 200);
    assert!(response.body.contains("BND-001.1"), "{}", response.body);
    let listed = counts();
    assert_eq!(listed.record_reads, 5, "{listed:?}");
    assert_eq!(listed.record_parses, 5, "{listed:?}");
    assert_eq!(listed.directory_scans, 1, "{listed:?}");
    assert_eq!(listed.archive_scans, 0, "{listed:?}");
}

fn assert_simple_list_reads() {
    let project = widget_project();
    let server = browser(&project);
    reset();
    let response = server.handle("/types/widget/records");
    set_status(&response, 200);
    let first = row(&response.body, "WGT-001");
    assert!(first.contains(">review<"), "{first}");
    assert!(first.contains(">platform<"), "{first}");
    let listed = counts();
    assert_eq!(listed.record_reads, 2, "{listed:?}");
    assert_eq!(listed.record_parses, 2, "{listed:?}");
    assert_eq!(listed.directory_scans, 1, "{listed:?}");
    assert_eq!(listed.archive_scans, 0, "{listed:?}");
}

fn assert_detail_still_loads_members() {
    let project = bundle_project();
    let server = browser(&project);
    reset();
    let response = server.handle("/records/BND-001");
    set_status(&response, 200);
    assert!(
        response.body.contains("data-member=\"BND-001.1\""),
        "{}",
        response.body
    );
    let detail = counts();
    assert_eq!(detail.record_reads, 6, "{detail:?}");
    assert_eq!(detail.record_parses, 6, "{detail:?}");
    assert_eq!(detail.directory_scans, 2, "{detail:?}");
    assert_eq!(detail.archive_scans, 1, "{detail:?}");
}
