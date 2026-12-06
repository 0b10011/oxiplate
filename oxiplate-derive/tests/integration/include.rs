use alloc::format;

use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(r#"{% include "extends.html.oxip" %}"#)]
struct Include {
    title: &'static str,
    message: &'static str,
}

#[test]
fn include() {
    let data = Include {
        title: "Oxiplate Example",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Oxiplate Example</title>\n<h1>Oxiplate Example</h1>\n  <p>Hello \
         world!</p>\n"
    );
}

#[test]
fn include_block_none() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include "block.html.oxip" %}"#)]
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
fn include_block_title() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include title from "block.html.oxip" %}"#)]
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
fn include_block_content() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include content from "block.html.oxip" %}"#)]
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
fn include_block_extends() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include content from "extends.html.oxip" %}"#)]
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
fn external_block_none() {
    #[derive(Oxiplate)]
    #[oxiplate("block.html.oxip")]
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
fn external_block_title() {
    #[derive(Oxiplate)]
    #[oxiplate(title from "block.html.oxip")]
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
fn external_block_content() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "block.html.oxip")]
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
fn external_block_extends() {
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

#[derive(Oxiplate)]
#[oxiplate_inline(r#"{% include "include-deep.html.oxip" %}"#)]
struct IncludeDeep {
    title: &'static str,
    message: &'static str,
}

#[test]
fn include_deep() {
    let data = IncludeDeep {
        title: "Oxiplate Example",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<h1>Oxiplate Example</h1>\n<p>foo</p>\n\n<p>Hello world!</p>\n"
    );
}
