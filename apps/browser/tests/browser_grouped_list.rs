//! Integration tests for the grouped-record browser list hierarchy and collapsing.

// TASK-022: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use common::{assert_ordered, browser, bundle_project, row, set_status};

const GROUP_THEN_MEMBER_ORDER: &[&str] = &[
    "data-id=\"BND-001\"",
    "data-id=\"BND-001.1\"",
    "data-id=\"BND-001.2\"",
    "data-id=\"BND-002\"",
    "data-id=\"BND-002.1\"",
];

fn open(uri: &str) -> String {
    let project = bundle_project();
    let response = browser(&project).handle(uri);
    set_status(&response, 200);
    response.body
}

#[test]
fn should_merge_group_rows_and_member_rows_in_group_then_member_order() {
    let body = open("/types/bundle/records");
    assert_ordered(&body, GROUP_THEN_MEMBER_ORDER);
    let first = body
        .find("data-id=\"BND-001\"")
        .expect("the first group row is present");
    let second = body
        .find("data-id=\"BND-002\"")
        .expect("the second group row is present");
    let between = &body[first..second];
    assert!(between.contains("data-id=\"BND-001.1\""));
    assert!(between.contains("data-id=\"BND-001.2\""));
    assert!(!between.contains("data-id=\"BND-002.1\""));
}

#[test]
fn should_keep_member_rows_read_only_and_without_a_reference_list() {
    let body = open("/types/bundle/records");
    let group = row(&body, "BND-001");
    let member = row(&body, "BND-001.1");
    for listed in [group, member] {
        for absent in ["References", "references", "REQ-001", "expandable"] {
            assert!(!listed.contains(absent), "found {absent:?} in {listed}");
        }
        assert!(listed.contains("alpha"), "the labels are shown: {listed}");
    }
    assert!(
        !member.contains("group-toggle"),
        "members are read-only: {member}"
    );
    assert!(!member.contains("/edit"), "members are read-only: {member}");
}

#[test]
fn should_start_every_group_collapsed() {
    let body = open("/types/bundle/records");
    for group in ["BND-001", "BND-002"] {
        let listed = row(&body, group);
        assert!(
            listed.contains("aria-expanded=\"false\""),
            "the {group} toggle is collapsed: {listed}"
        );
    }
    for member in ["BND-001.1", "BND-001.2", "BND-002.1"] {
        let listed = row(&body, member);
        assert!(
            listed.contains(" hidden"),
            "the {member} row is hidden: {listed}"
        );
    }
}

#[test]
fn should_show_only_the_members_of_the_named_group() {
    let body = open("/types/bundle/records?expanded=BND-001");
    assert!(row(&body, "BND-001").contains("aria-expanded=\"true\""));
    assert!(row(&body, "BND-002").contains("aria-expanded=\"false\""));
    for member in ["BND-001.1", "BND-001.2"] {
        assert!(
            !row(&body, member).contains(" hidden"),
            "the {member} row is visible"
        );
    }
    assert!(
        row(&body, "BND-002.1").contains(" hidden"),
        "BND-002 stays collapsed"
    );
    assert_ordered(&body, &GROUP_THEN_MEMBER_ORDER[..4]);
}

#[test]
fn should_ignore_an_expanded_group_that_names_no_group() {
    for query in ["expanded=BND-999", "expanded=ghost", "expanded="] {
        let body = open(&format!("/types/bundle/records?{query}"));
        for group in ["BND-001", "BND-002"] {
            assert!(row(&body, group).contains("aria-expanded=\"false\""));
        }
        for member in ["BND-001.1", "BND-001.2", "BND-002.1"] {
            assert!(row(&body, member).contains(" hidden"));
        }
        assert!(!body.contains("ghost"));
        assert!(!body.contains("BND-999"));
    }
}

#[test]
fn should_keep_an_unnamed_group_collapsed_while_another_is_named() {
    let body = open("/types/bundle/records?expanded=BND-001&expanded=ghost");
    assert!(row(&body, "BND-001").contains("aria-expanded=\"true\""));
    assert!(row(&body, "BND-002").contains("aria-expanded=\"false\""));
    assert!(!row(&body, "BND-001.1").contains(" hidden"));
    assert!(row(&body, "BND-002.1").contains(" hidden"));
}

#[test]
fn should_toggle_only_the_named_groups_member_rows() {
    let body = open("/types/bundle/records?expanded=BND-001");
    let first = row(&body, "BND-001");
    let second = row(&body, "BND-002");
    assert!(first.contains("data-group=\"BND-001\""));
    assert!(second.contains("data-group=\"BND-002\""));
    assert!(
        !row(&body, "BND-001.2").contains("hidden"),
        "BND-001 members are shown"
    );
    assert!(
        row(&body, "BND-002.1").contains("data-group=\"BND-002\""),
        "the member carries its owning group"
    );
}

#[test]
fn should_render_a_keyboard_operable_toggle_link_with_aria_expanded() {
    let collapsed = open("/types/bundle/records");
    let toggle = row(&collapsed, "BND-001");
    assert!(
        toggle
            .contains("<a class=\"group-toggle\" href=\"/types/bundle/records?expanded=BND-001\""),
        "the toggle is a link: {toggle}"
    );
    assert!(toggle.contains("aria-expanded=\"false\""));
    let expanded = open("/types/bundle/records?expanded=BND-001");
    assert!(
        row(&expanded, "BND-001").contains("href=\"/types/bundle/records\""),
        "activating the named group collapses it without JavaScript"
    );
}

#[test]
fn should_provide_a_javascript_toggle_that_flips_hidden() {
    let project = bundle_project();
    let browser = browser(&project);
    let page = browser.handle("/types/bundle/records");
    set_status(&page, 200);
    assert!(
        page.body
            .contains("<script src=\"/assets/app.js\" defer></script>"),
        "the optional toggle script is bundled"
    );
    assert!(page.body.contains("data-group=\"BND-001\""));
    let script = browser.handle("/assets/app.js");
    set_status(&script, 200);
    assert_eq!(script.content_type, "text/javascript; charset=utf-8");
    for expected in ["addEventListener", "aria-expanded", "hidden"] {
        assert!(script.body.contains(expected), "the script uses {expected}");
    }
    for absent in ["http://", "https://", "//cdn"] {
        assert!(!page.body.contains(absent), "found outbound {absent:?}");
    }
}
