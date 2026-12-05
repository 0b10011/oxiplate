use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn list() {
    #[derive(Oxiplate)]
    #[oxiplate_inline("hello world")]
    struct Data;

    assert_eq!(format!("{Data}"), "hello world");
}

#[test]
fn name_value() {
    #[derive(Oxiplate)]
    #[oxiplate_inline = "hello world"]
    struct Data;

    assert_eq!(format!("{Data}"), "hello world");
}
