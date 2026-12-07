use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn none() {
    #[derive(Oxiplate)]
    #[oxiplate("block/inner.html.oxip")]
    struct Data;

    assert_eq!(
        format!("{Data}"),
        "<!DOCTYPE html>\n<header>Title: Subtitle</header>\n<article>Content \
         Inner</article>\n<footer>Footer</footer>\n"
    );
}

#[test]
fn title() {
    #[derive(Oxiplate)]
    #[oxiplate(title from "block/inner.html.oxip")]
    struct Data;

    assert_eq!(format!("{Data}"), "Title: Subtitle");
}

#[test]
fn subtitle() {
    #[derive(Oxiplate)]
    #[oxiplate(subtitle from "block/inner.html.oxip")]
    struct Data;

    assert_eq!(format!("{Data}"), "Subtitle");
}

#[test]
fn content() {
    #[derive(Oxiplate)]
    #[oxiplate(content from "block/inner.html.oxip")]
    struct Data;

    assert_eq!(format!("{Data}"), "Content Inner");
}

#[test]
fn inner() {
    #[derive(Oxiplate)]
    #[oxiplate(inner from "block/inner.html.oxip")]
    struct Data;

    assert_eq!(format!("{Data}"), "Inner");
}

#[test]
fn footer() {
    #[derive(Oxiplate)]
    #[oxiplate(footer from "block/inner.html.oxip")]
    struct Data;

    assert_eq!(format!("{Data}"), "Footer");
}
