use alloc::format;

use oxiplate_derive::Oxiplate;
#[oxiplate_inline(r#"{% include "extends.html.oxip" %}"#)]
struct Include {
    title: &'static str,
    message: &'static str,
}
impl ::core::fmt::Display for Include {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str("<!DOCTYPE html>\n<title>")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.title)))?;
        oxiplate_formatter.write_str("</title>\n")?;
        {
            oxiplate_formatter.write_str("<h1>")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.title)))?;
            oxiplate_formatter.write_str("</h1>\n  <p>")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.message)))?;
            oxiplate_formatter.write_str("</p>")?;
        }
        oxiplate_formatter.write_str("\n")?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "include::include"]
#[doc(hidden)]
pub static include: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 13usize,
        start_col: 4usize,
        end_line: 13usize,
        end_col: 11usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include()),
    ),
};
fn include() {
    let data = Include {
        title: "Oxiplate Example",
        message: "Hello world!",
    };
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", data)) }),
            &"<!DOCTYPE html>\n<title>Oxiplate Example</title>\n<h1>Oxiplate Example</h1>\n  \
              <p>Hello world!</p>\n",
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
#[rustc_test_marker = "include::include_block_none"]
#[doc(hidden)]
pub static include_block_none: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include_block_none"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 27usize,
        start_col: 4usize,
        end_line: 27usize,
        end_col: 22usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include_block_none()),
    ),
};
fn include_block_none() {
    #[oxiplate_inline(r#"{% include "block.html.oxip" %}"#)]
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
#[rustc_test_marker = "include::include_block_title"]
#[doc(hidden)]
pub static include_block_title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include_block_title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 48usize,
        start_col: 4usize,
        end_line: 48usize,
        end_col: 23usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include_block_title()),
    ),
};
fn include_block_title() {
    #[oxiplate_inline(r#"{% include title from "block.html.oxip" %}"#)]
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
#[rustc_test_marker = "include::include_block_content"]
#[doc(hidden)]
pub static include_block_content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include_block_content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 69usize,
        start_col: 4usize,
        end_line: 69usize,
        end_col: 25usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include_block_content()),
    ),
};
fn include_block_content() {
    #[oxiplate_inline(r#"{% include content from "block.html.oxip" %}"#)]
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
#[rustc_test_marker = "include::include_block_extends"]
#[doc(hidden)]
pub static include_block_extends: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include_block_extends"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 90usize,
        start_col: 4usize,
        end_line: 90usize,
        end_col: 25usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include_block_extends()),
    ),
};
fn include_block_extends() {
    #[oxiplate_inline(r#"{% include content from "extends.html.oxip" %}"#)]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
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
extern crate test;
#[rustc_test_marker = "include::external_block_none"]
#[doc(hidden)]
pub static external_block_none: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::external_block_none"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 111usize,
        start_col: 4usize,
        end_line: 111usize,
        end_col: 23usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(external_block_none()),
    ),
};
fn external_block_none() {
    #[oxiplate("block.html.oxip")]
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
#[rustc_test_marker = "include::external_block_title"]
#[doc(hidden)]
pub static external_block_title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::external_block_title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 132usize,
        start_col: 4usize,
        end_line: 132usize,
        end_col: 24usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(external_block_title()),
    ),
};
fn external_block_title() {
    #[oxiplate(title from "block.html.oxip")]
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
#[rustc_test_marker = "include::external_block_content"]
#[doc(hidden)]
pub static external_block_content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::external_block_content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 153usize,
        start_col: 4usize,
        end_line: 153usize,
        end_col: 26usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(external_block_content()),
    ),
};
fn external_block_content() {
    #[oxiplate(content from "block.html.oxip")]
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
#[rustc_test_marker = "include::external_block_extends"]
#[doc(hidden)]
pub static external_block_extends: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::external_block_extends"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 174usize,
        start_col: 4usize,
        end_line: 174usize,
        end_col: 26usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(external_block_extends()),
    ),
};
fn external_block_extends() {
    #[oxiplate(content from "extends.html.oxip")]
    struct Data {
        title: &'static str,
        message: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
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
#[oxiplate_inline(r#"{% include "include-deep.html.oxip" %}"#)]
struct IncludeDeep {
    title: &'static str,
    message: &'static str,
}
impl ::core::fmt::Display for IncludeDeep {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str("<h1>")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.title)))?;
        oxiplate_formatter.write_str("</h1>\n")?;
        oxiplate_formatter.write_str("<p>foo</p>\n")?;
        oxiplate_formatter.write_str("\n<p>")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.message)))?;
        oxiplate_formatter.write_str("</p>\n")?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "include::include_deep"]
#[doc(hidden)]
pub static include_deep: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("include::include_deep"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/include.rs",
        start_line: 202usize,
        start_col: 4usize,
        end_line: 202usize,
        end_col: 16usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(include_deep()),
    ),
};
fn include_deep() {
    let data = IncludeDeep {
        title: "Oxiplate Example",
        message: "Hello world!",
    };
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", data)) }),
            &"<h1>Oxiplate Example</h1>\n<p>foo</p>\n\n<p>Hello world!</p>\n",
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
