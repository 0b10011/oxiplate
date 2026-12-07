use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_inline(html; "hello world")]
struct Data;

fn main() {}
