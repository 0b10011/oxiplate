use alloc::format;

use oxiplate_derive::Oxiplate;
extern crate test;
#[rustc_test_marker = "blocks::nested::full"]
#[doc(hidden)]
pub static full: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested::full"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested.rs",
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
        || test::assert_test_result(full()),
    ),
};
fn full() {
    #[oxiplate_inline(
        r#"<!DOCTYPE html>
{%- block wrapper -%}
    <article>
        {%- block title -%}
            <h1>{{ title }}</h1>
        {%- endblock -%}
        {%- block content -%}
            <p>{{ content }}</p>
        {%- endblock -%}
    </article>
{%- endblock -%}
"#
    )]
    struct Data {
        title: &'static str,
        content: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("<!DOCTYPE html>")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<article>")?;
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
                    {
                        {}
                        {
                            oxiplate_formatter.write_str("<p>")?;
                            oxiplate_formatter
                                .write_str(&alloc::string::ToString::to_string(&(self.content)))?;
                            oxiplate_formatter.write_str("</p>")?;
                        }
                        {}
                        {}
                    }
                    oxiplate_formatter.write_str("</article>")?;
                }
                {}
                {}
            }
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
                        content: "Content"
                    }
                ))
            }),
            &"<!DOCTYPE html><article><h1>Title</h1><p>Content</p></article>",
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
#[rustc_test_marker = "blocks::nested::wrapper"]
#[doc(hidden)]
pub static wrapper: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested::wrapper"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested.rs",
        start_line: 40usize,
        start_col: 4usize,
        end_line: 40usize,
        end_col: 11usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(wrapper()),
    ),
};
fn wrapper() {
    #[oxiplate_inline(wrapper from
    r#"<!DOCTYPE html>
{%- block wrapper -%}
    <article>
        {%- block title -%}
            <h1>{{ title }}</h1>
        {%- endblock -%}
        {%- block content -%}
            <p>{{ content }}</p>
        {%- endblock -%}
    </article>
{%- endblock -%}
"#)]
    struct Data {
        title: &'static str,
        content: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("")?;
            {
                {}
                {
                    oxiplate_formatter.write_str("<article>")?;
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
                    {
                        {}
                        {
                            oxiplate_formatter.write_str("<p>")?;
                            oxiplate_formatter
                                .write_str(&alloc::string::ToString::to_string(&(self.content)))?;
                            oxiplate_formatter.write_str("</p>")?;
                        }
                        {}
                        {}
                    }
                    oxiplate_formatter.write_str("</article>")?;
                }
                {}
                {}
            }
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
                        content: "Content"
                    }
                ))
            }),
            &"<article><h1>Title</h1><p>Content</p></article>",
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
#[rustc_test_marker = "blocks::nested::title"]
#[doc(hidden)]
pub static title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested::title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested.rs",
        start_line: 72usize,
        start_col: 4usize,
        end_line: 72usize,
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
    #[oxiplate_inline(title from
    r#"<!DOCTYPE html>
{%- block wrapper -%}
    <article>
        {%- block title -%}
            <h1>{{ title }}</h1>
        {%- endblock -%}
        {%- block content -%}
            <p>{{ content }}</p>
        {%- endblock -%}
    </article>
{%- endblock -%}
"#)]
    struct Data {
        title: &'static str,
        content: &'static str,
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
                    {
                        {}
                        {
                            oxiplate_formatter.write_str("")?;
                            let _ = self.content;
                            oxiplate_formatter.write_str("")?;
                        }
                        {}
                        {}
                    }
                    oxiplate_formatter.write_str("")?;
                }
                {}
                {}
            }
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
                        content: "Content"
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
#[rustc_test_marker = "blocks::nested::content"]
#[doc(hidden)]
pub static content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested::content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested.rs",
        start_line: 104usize,
        start_col: 4usize,
        end_line: 104usize,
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
    #[oxiplate_inline(content from
    r#"<!DOCTYPE html>
{%- block wrapper -%}
    <article>
        {%- block title -%}
            <h1>{{ title }}</h1>
        {%- endblock -%}
        {%- block content -%}
            <p>{{ content }}</p>
        {%- endblock -%}
    </article>
{%- endblock -%}
"#)]
    struct Data {
        title: &'static str,
        content: &'static str,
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
                    {
                        {}
                        {
                            oxiplate_formatter.write_str("<p>")?;
                            oxiplate_formatter
                                .write_str(&alloc::string::ToString::to_string(&(self.content)))?;
                            oxiplate_formatter.write_str("</p>")?;
                        }
                        {}
                        {}
                    }
                    oxiplate_formatter.write_str("")?;
                }
                {}
                {}
            }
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
                        content: "Content"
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
