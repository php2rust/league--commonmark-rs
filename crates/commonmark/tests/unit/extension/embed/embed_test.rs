//! Upstream: league/commonmark tests/unit/Extension/Embed/EmbedTest.php

use php2rs_league_commonmark::extension::embed::Embed;

const CODE: &str = r#"<iframe width="560" height="315" src="https://www.youtube.com/embed/dQw4w9WgXcQ" title="YouTube video player" frameborder="0" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture" allowfullscreen></iframe>"#;

#[test]
fn testConstructorGettersAndSetters() {
    let mut embed = Embed::new("https://www.youtube.com/watch?v=dQw4w9WgXcQ", None);

    assert_eq!(
        embed.get_url(),
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );
    assert_eq!(embed.get_embed_code(), None);

    embed.set_embed_code(Some(CODE.to_owned()));
    assert_eq!(embed.get_embed_code(), Some(CODE));
}
