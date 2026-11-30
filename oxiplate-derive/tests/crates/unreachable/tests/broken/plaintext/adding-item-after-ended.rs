use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(r#"{% plaintext %}{% endplaintext %}{{ "b" }}"#)]
struct Data;

fn main() {
    print!("{}", Data);
}
