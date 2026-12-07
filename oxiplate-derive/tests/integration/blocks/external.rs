use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn block_none() {
    #[derive(Oxiplate)]
    #[oxiplate("block/block.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<!DOCTYPE html>\n<h1>Title</h1>\n<p>Content</p>\n"
    );
}

#[test]
fn block_title() {
    #[derive(Oxiplate)]
    #[oxiplate(title from "block/block.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<h1>Title</h1>"
    );
}

#[test]
fn block_content() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "block/block.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<p>Content</p>"
    );
}

#[test]
fn block_extends() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "extends.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        "<h1>Oxiplate Example</h1>\n  <p>Hello world!</p>"
    );
}

#[test]
fn block_extends_deep() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "extends-deep.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        "<h1>Oxiplate Example</h1>\n  <p>Hello world!</p>"
    );
}
