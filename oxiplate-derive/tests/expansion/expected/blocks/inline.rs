use alloc::format;

use oxiplate_derive::Oxiplate;
extern crate test;
#[rustc_test_marker = "blocks::inline::block_none"]
#[doc(hidden)]
pub static block_none: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::inline::block_none"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/inline.rs",
        start_line: 6usize,
        start_col: 4usize,
        end_line: 6usize,
        end_col: 14usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(block_none()),
    ),
};
fn block_none() {
    #[oxiplate_inline(
        r#"<!DOCTYPE html>
{% block title -%}
    <h1>{{ title }}</h1>
{%- endblock %}
{% block content -%}
    <p>{{ message }}</p>
{%- endblock %}
"#
    )]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("<!DOCTYPE html>\n")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<h1>")?;
                    oxiplate_formatter
                        .write_str(&alloc::string::ToString::to_string(&(self.title)))?;
                    oxiplate_formatter.write_str("</h1>")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("\n")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<p>")?;
                    oxiplate_formatter
                        .write_str(&alloc::string::ToString::to_string(&(self.message)))?;
                    oxiplate_formatter.write_str("</p>")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("\n")?;
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    Data {
                        title: "Title",
                        message: "Content"
                    }
                ))
            }),
            &"<!DOCTYPE html>\n<h1>Title</h1>\n<p>Content</p>\n",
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
#[rustc_test_marker = "blocks::inline::block_title"]
#[doc(hidden)]
pub static block_title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::inline::block_title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/inline.rs",
        start_line: 36usize,
        start_col: 4usize,
        end_line: 36usize,
        end_col: 15usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(block_title()),
    ),
};
fn block_title() {
    #[oxiplate_inline(title from
    r#"<!DOCTYPE html>
{% block title -%}
    <h1>{{ title }}</h1>
{%- endblock %}
{% block content -%}
    <p>{{ message }}</p>
{%- endblock %}
"#)]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<h1>")?;
                    oxiplate_formatter
                        .write_str(&alloc::string::ToString::to_string(&(self.title)))?;
                    oxiplate_formatter.write_str("</h1>")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("")?;
                    let _ = self.message;
                    oxiplate_formatter.write_str("")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("")?;
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    Data {
                        title: "Title",
                        message: "Content"
                    }
                ))
            }),
            &"<h1>Title</h1>",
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
#[rustc_test_marker = "blocks::inline::block_content"]
#[doc(hidden)]
pub static block_content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::inline::block_content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/inline.rs",
        start_line: 64usize,
        start_col: 4usize,
        end_line: 64usize,
        end_col: 17usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(block_content()),
    ),
};
fn block_content() {
    #[oxiplate_inline(content from
    r#"<!DOCTYPE html>
{% block title -%}
    <h1>{{ title }}</h1>
{%- endblock %}
{% block content -%}
    <p>{{ message }}</p>
{%- endblock %}
"#)]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("")?;
                    let _ = self.title;
                    oxiplate_formatter.write_str("")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<p>")?;
                    oxiplate_formatter
                        .write_str(&alloc::string::ToString::to_string(&(self.message)))?;
                    oxiplate_formatter.write_str("</p>")?;
                }
                {}
                {}
            }
            oxiplate_formatter.write_str("")?;
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    Data {
                        title: "Title",
                        message: "Content"
                    }
                ))
            }),
            &"<p>Content</p>",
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
#[rustc_test_marker = "blocks::inline::block_extends"]
#[doc(hidden)]
pub static block_extends: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::inline::block_extends"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/inline.rs",
        start_line: 92usize,
        start_col: 4usize,
        end_line: 92usize,
        end_col: 17usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(block_extends()),
    ),
};
fn block_extends() {
    #[oxiplate_inline(content from
    r#"
{% extends "extends-wrapper.html.oxip" %}
{% block content -%}
  <h1>{{ title }}</h1>
  <p>{{ message }}</p>
{%- endblock %}
"#)]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("")?;
            oxiplate_formatter.write_str("")?;
            let _ = self.title;
            oxiplate_formatter.write_str("")?;
            {
                oxiplate_formatter.write_str("<h1>")?;
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.title)))?;
                oxiplate_formatter.write_str("</h1>\n  <p>")?;
                oxiplate_formatter
                    .write_str(&alloc::string::ToString::to_string(&(self.message)))?;
                oxiplate_formatter.write_str("</p>")?;
            }
            oxiplate_formatter.write_str("")?;
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    Data {
                        title: "Oxiplate Example",
                        message: "Hello world!",
                    }
                ))
            }),
            &"<h1>Oxiplate Example</h1>\n  <p>Hello world!</p>",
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
