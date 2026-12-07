use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(r#"{% include content form "include.html.oxip" %}"#)]
struct Data;

fn main() {
    print!("{}", Data);
}
