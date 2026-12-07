use oxiplate_derive::Oxiplate;

fn main() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include missing from "block/block.html.oxip" %}"#)]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    print!(
        "{}",
        Data {
            title: "Title",
            message: "Content",
        }
    );
}
