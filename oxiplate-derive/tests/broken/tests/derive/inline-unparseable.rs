use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(content from html html html)]
struct Data;

fn main() {
    print!("{}", Data);
}
