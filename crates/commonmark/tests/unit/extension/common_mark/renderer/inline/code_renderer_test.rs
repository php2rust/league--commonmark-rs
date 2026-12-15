//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/CodeRendererTest.php

use commonmark::extension::common_mark::node::inline::Code;
use commonmark::extension::common_mark::renderer::inline::CodeRenderer;
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_inline,
};

#[test]
fn testRender() {
    let inline = Code::node("echo \"hello world\";");
    inline
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result = element(CodeRenderer.render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "code");
    assert!(
        result
            .get_contents_as_string()
            .contains("echo &quot;hello world&quot;;")
    );
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        CodeRenderer.render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
