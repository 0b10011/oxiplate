use oxiplate_derive::Oxiplate;

fn main() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(r#"{% include oxiplate_hide_content from "block/block.html.oxip" %}"#)]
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
