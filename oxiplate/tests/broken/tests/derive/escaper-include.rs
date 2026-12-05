use oxiplate::prelude::*;

#[derive(Oxiplate)]
#[oxiplate_include(raw: "external.html.oxip")]
struct Data {
    title: &'static str,
    message: &'static str,
}

fn main() {
    print!(
        "{}",
        Data {
            title: "Hello",
            message: "World."
        }
    );
}
