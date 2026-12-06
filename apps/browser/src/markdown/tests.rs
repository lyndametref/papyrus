//! Unit tests for the Markdown-to-HTML conversion of prose fields.

use super::to_html;

#[test]
fn should_render_headings_and_paragraphs() {
    assert_eq!(
        to_html("# Title\n\nSome *text*."),
        "<h1>Title</h1><p>Some <em>text</em>.</p>"
    );
}

#[test]
fn should_render_emphasis_strong_and_inline_code() {
    assert_eq!(
        to_html("This is **strong** and _emphasised_ and `code`."),
        "<p>This is <strong>strong</strong> and <em>emphasised</em> and <code>code</code>.</p>"
    );
}

#[test]
fn should_render_unordered_and_ordered_lists() {
    assert_eq!(to_html("- One\n- Two"), "<ul><li>One</li><li>Two</li></ul>");
    assert_eq!(
        to_html("1. One\n2. Two"),
        "<ol><li>One</li><li>Two</li></ol>"
    );
}

#[test]
fn should_render_a_pipe_table() {
    assert_eq!(
        to_html("| A | B |\n| --- | --- |\n| 1 | 2 |"),
        "<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>"
    );
}

#[test]
fn should_render_fenced_code_blocks_and_blockquotes() {
    assert_eq!(
        to_html("```\nlet x = 1;\n```"),
        "<pre><code>let x = 1;\n</code></pre>"
    );
    assert_eq!(
        to_html("> A quote"),
        "<blockquote><p>A quote</p></blockquote>"
    );
}

#[test]
fn should_render_a_link_to_a_local_record() {
    assert_eq!(
        to_html("See [WGT-002](/records/WGT-002)."),
        "<p>See <a href=\"/records/WGT-002\">WGT-002</a>.</p>"
    );
}

#[test]
fn should_escape_raw_html_and_ampersands() {
    assert_eq!(
        to_html("<script>alert(1)</script> & more"),
        "<p>&lt;script&gt;alert(1)&lt;/script&gt; &amp; more</p>"
    );
}

#[test]
fn should_not_render_a_script_url_as_a_link() {
    assert_eq!(to_html("[click](javascript:alert(1))"), "<p>click</p>");
}
