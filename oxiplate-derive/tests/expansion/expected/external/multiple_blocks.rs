use alloc::format;

use oxiplate_derive::Oxiplate;
#[oxiplate = "./multiple-blocks-inner.html.oxip"]
struct Data;
impl ::core::fmt::Display for Data {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str("<!DOCTYPE html>\n<header>")?;
        oxiplate_formatter.write_str("header")?;
        oxiplate_formatter.write_str("</header>\n<main>")?;
        oxiplate_formatter.write_str("main")?;
        oxiplate_formatter.write_str("</main>\n<footer>")?;
        oxiplate_formatter.write_str("footer")?;
        oxiplate_formatter.write_str("</footer>")?;
        let _ =
            b"<!DOCTYPE html>\n<header>{% block header %}{% endblock %}</header>\n<main>{% block main %}{% endblock %}</main>\n<footer>{% block footer %}{% endblock %}</footer>";
        let _ =
            b"{% extends \"multiple-blocks.html.oxip\" %}\n\n{% block header %}header{% endblock %}\n{% block main %}main{% endblock %}\n{% block footer %}footer{% endblock %}";
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "external::multiple_blocks::multiple_blocks"]
#[doc(hidden)]
pub static multiple_blocks: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("external::multiple_blocks::multiple_blocks"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/external/multiple_blocks.rs",
        start_line: 10usize,
        start_col: 4usize,
        end_line: 10usize,
        end_col: 19usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(multiple_blocks()),
    ),
};
fn multiple_blocks() {
    let data = Data;
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", data)) }),
            &"<!DOCTYPE html>\n<header>header</header>\n<main>main</main>\n<footer>footer</footer>",
        ) {
            (left_val, right_val) => {
                if !(*left_val == *right_val) {
                    let kind = ::core::panicking::AssertKind::Eq;
                    ::core::panicking::assert_failed(
                        kind,
                        &*left_val,
                        &*right_val,
                        ::core::option::Option::None,
                    );
                }
            }
        }
    };
}
