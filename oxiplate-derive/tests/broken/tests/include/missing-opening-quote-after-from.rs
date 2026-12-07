use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(r#"{% include content from include.html.oxip" %}"#)]
struct Data;

fn main() {
    print!("{}", Data);
}
