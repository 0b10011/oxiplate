use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(html: content from format!("oops"))]
struct Inline;

#[derive(Oxiplate)]
#[oxiplate = format!("oops")]
struct External;

fn main() {
    print!("{}", Inline);
    print!("{}", External);
}
