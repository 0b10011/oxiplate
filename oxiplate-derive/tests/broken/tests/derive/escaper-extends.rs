use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate_extends(raw: "extends.html.oxip")]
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
