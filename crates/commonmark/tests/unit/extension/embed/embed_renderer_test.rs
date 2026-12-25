//! Upstream: league/commonmark tests/unit/Extension/Embed/EmbedRendererTest.php

use php2rs_league_commonmark::extension::embed::{Embed, EmbedRenderer};
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, string};

const CODE: &str = r#"<iframe width="560" height="315" src="https://www.youtube.com/embed/dQw4w9WgXcQ" title="YouTube video player" frameborder="0" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture" allowfullscreen></iframe>"#;

#[test]
fn testRender() {
    let renderer = EmbedRenderer;

    let embed = Embed::node("https://www.youtube.com/watch?v=dQw4w9WgXcQ", None);
    embed
        .downcast_mut::<Embed>()
        .unwrap()
        .set_embed_code(Some(CODE.to_owned()));

    // `$this->createStub(ChildNodeRendererInterface::class)`
    let child_renderer = FakeChildNodeRenderer::default();

    assert_eq!(string(renderer.render(&embed, &child_renderer)), CODE);
}
