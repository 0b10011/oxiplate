use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn none() {
    #[derive(Oxiplate)]
    #[oxiplate("block/include.html.oxip")]
    struct Data;

    assert_eq!(
        format!("{Data}"),
        "<!DOCTYPE html><h1>Title</h1><h2>Title2</h2><p>Content2</p><p>Content</p><h2>Title3</\
         h2><p>Content3</p>\n"
    );
}

#[test]
fn title() {
    #[derive(Oxiplate)]
    #[oxiplate(title from "block/include.html.oxip")]
    struct Data;

    assert_eq!(
        format!("{Data}"),
        "<h1>Title</h1><h2>Title2</h2><p>Content2</p>"
    );
}

#[test]
fn content() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "block/include.html.oxip")]
    struct Data;

    assert_eq!(
        format!("{Data}"),
        "<p>Content</p><h2>Title3</h2><p>Content3</p>"
    );
}
