use alloc::format;

use oxiplate_derive::Oxiplate;
extern crate test;
#[rustc_test_marker = "blocks::nested_include::none"]
#[doc(hidden)]
pub static none: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_include::none"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_include.rs",
        start_line: 6usize,
        start_col: 4usize,
        end_line: 6usize,
        end_col: 8usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(none()),
    ),
};
fn none() {
    #[oxiplate("block/include.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("<!DOCTYPE html>")?;
            oxiplate_formatter.write_str("<h1>Title</h1>")?;
            oxiplate_formatter.write_str("<h2>Title2</h2>")?;
            oxiplate_formatter.write_str("<p>Content2</p>")?;
            let _ =
                b"{%- block title -%}\n    <h2>Title2</h2>\n{%- endblock %}\n{%- block content -%}\n    <p>Content2</p>\n{%- endblock -%}\n";
            oxiplate_formatter.write_str("<p>Content</p>")?;
            {
                {
                    let title = "Title3";
                    oxiplate_formatter.write_str("<h2>")?;
                    oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(title)))?;
                    oxiplate_formatter.write_str("</h2>")?;
                }
                let content = "Content3";
                oxiplate_formatter.write_str("<p>")?;
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(content)))?;
                oxiplate_formatter.write_str("</p>")?;
            }
            let _ =
                b"{%- block title -%}\n    {% let title = \"Title3\" -%}\n    <h2>{{ title }}</h2>\n{%- endblock %}\n{%- let content = \"Content3\" -%}\n{%- block content -%}\n    <p>{{ content }}</p>\n{%- endblock -%}\n";
            oxiplate_formatter.write_str("\n")?;
            let _ =
                b"<!DOCTYPE html>\n{%- block title -%}\n    <h1>Title</h1>\n\n    {%- include \"block/include-inner.html.oxip\" -%}\n{%- endblock -%}\n{%- block content -%}\n    <p>Content</p>\n\n    {%- include \"block/include-inner-let.html.oxip\" -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"<!DOCTYPE html><h1>Title</h1><h2>Title2</h2><p>Content2</p><p>Content</\
              p><h2>Title3</h2><p>Content3</p>\n",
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
extern crate test;
#[rustc_test_marker = "blocks::nested_include::title"]
#[doc(hidden)]
pub static title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_include::title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_include.rs",
        start_line: 19usize,
        start_col: 4usize,
        end_line: 19usize,
        end_col: 9usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(title()),
    ),
};
fn title() {
    #[oxiplate(title from "block/include.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("<h1>Title</h1>")?;
            oxiplate_formatter.write_str("<h2>Title2</h2>")?;
            oxiplate_formatter.write_str("<p>Content2</p>")?;
            let _ =
                b"{%- block title -%}\n    <h2>Title2</h2>\n{%- endblock %}\n{%- block content -%}\n    <p>Content2</p>\n{%- endblock -%}\n";
            {
                {
                    let title = "Title3";
                    let _ = title;
                }
                let content = "Content3";
                let _ = content;
            }
            let _ =
                b"{%- block title -%}\n    {% let title = \"Title3\" -%}\n    <h2>{{ title }}</h2>\n{%- endblock %}\n{%- let content = \"Content3\" -%}\n{%- block content -%}\n    <p>{{ content }}</p>\n{%- endblock -%}\n";
            let _ =
                b"<!DOCTYPE html>\n{%- block title -%}\n    <h1>Title</h1>\n\n    {%- include \"block/include-inner.html.oxip\" -%}\n{%- endblock -%}\n{%- block content -%}\n    <p>Content</p>\n\n    {%- include \"block/include-inner-let.html.oxip\" -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"<h1>Title</h1><h2>Title2</h2><p>Content2</p>",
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
extern crate test;
#[rustc_test_marker = "blocks::nested_include::content"]
#[doc(hidden)]
pub static content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_include::content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_include.rs",
        start_line: 31usize,
        start_col: 4usize,
        end_line: 31usize,
        end_col: 11usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(content()),
    ),
};
fn content() {
    #[oxiplate(content from "block/include.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            let _ =
                b"{%- block title -%}\n    <h2>Title2</h2>\n{%- endblock %}\n{%- block content -%}\n    <p>Content2</p>\n{%- endblock -%}\n";
            oxiplate_formatter.write_str("<p>Content</p>")?;
            {
                {
                    let title = "Title3";
                    oxiplate_formatter.write_str("<h2>")?;
                    oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(title)))?;
                    oxiplate_formatter.write_str("</h2>")?;
                }
                let content = "Content3";
                oxiplate_formatter.write_str("<p>")?;
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(content)))?;
                oxiplate_formatter.write_str("</p>")?;
            }
            let _ =
                b"{%- block title -%}\n    {% let title = \"Title3\" -%}\n    <h2>{{ title }}</h2>\n{%- endblock %}\n{%- let content = \"Content3\" -%}\n{%- block content -%}\n    <p>{{ content }}</p>\n{%- endblock -%}\n";
            let _ =
                b"<!DOCTYPE html>\n{%- block title -%}\n    <h1>Title</h1>\n\n    {%- include \"block/include-inner.html.oxip\" -%}\n{%- endblock -%}\n{%- block content -%}\n    <p>Content</p>\n\n    {%- include \"block/include-inner-let.html.oxip\" -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"<p>Content</p><h2>Title3</h2><p>Content3</p>",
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
