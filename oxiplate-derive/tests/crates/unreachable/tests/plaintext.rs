use oxiplate_derive::Oxiplate;

#[test]
fn statement_reserved() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% plaintext %}{% e_reserved %}{% endplaintext %}"#)]
    struct Data;

    assert_eq!(format!("{Data}"), r#"{% e_reserved %}"#);
}
