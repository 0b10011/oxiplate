use oxiplate_derive::Oxiplate;

// Handles coverage of an empty else branch when checking for "plaintext".
#[derive(Oxiplate)]
#[oxiplate_inline("{% oxiplate_foo %}")]
struct Data;

fn main() {
    print!("{Data}");
}
