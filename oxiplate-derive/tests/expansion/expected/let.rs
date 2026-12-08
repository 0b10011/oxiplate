use alloc::vec::Vec;
use alloc::{format, vec};

use oxiplate_derive::Oxiplate;
extern crate test;
#[rustc_test_marker = "r#let::r#let"]
#[doc(hidden)]
pub static r#let: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::r#let"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 7usize,
        start_col: 4usize,
        end_line: 7usize,
        end_col: 9usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(r#let()),
    ),
};
fn r#let() {
    #[oxiplate_inline(
        r#"
{%- let _underscored_value = 19 %}
{{- _underscored_value }}
{%- let ignored_value = 19 %}
{%- let _ = ignored_value %}
{{ value }}
{%- let value = 19 %}
{{ value }}
{%- let value = "89" %}
{{ value }}
"#
    )]
    struct Data {
        value: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            let _underscored_value = 19;
            oxiplate_formatter
                .write_str(&alloc::string::ToString::to_string(&(_underscored_value)))?;
            let ignored_value = 19;
            let _ = ignored_value;
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 19;
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            let value = "89";
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            oxiplate_formatter.write_str("\n")?;
            ::core::result::Result::Ok(())
        }
    }
    let data = Data {
        value: "Hello world!",
    };
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", data)) }),
            &"19\nHello world!\n19\n89\n",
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
#[rustc_test_marker = "r#let::set"]
#[doc(hidden)]
pub static set: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::set"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 33usize,
        start_col: 4usize,
        end_line: 33usize,
        end_col: 7usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(set()),
    ),
};
fn set() {
    #[oxiplate_inline(
        r#"
{%- set _underscored_value = 19 %}
{{- _underscored_value }}
{%- set ignored_value = 19 %}
{%- set _ = ignored_value %}
{{ value }}
{%- set value = 19 %}
{{ value }}
{%- set value = "89" %}
{{ value }}
"#
    )]
    struct Data {
        value: &'static str,
    }
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            let _underscored_value = 19;
            oxiplate_formatter
                .write_str(&alloc::string::ToString::to_string(&(_underscored_value)))?;
            let ignored_value = 19;
            let _ = ignored_value;
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 19;
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            let value = "89";
            oxiplate_formatter.write_str("\n")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            oxiplate_formatter.write_str("\n")?;
            ::core::result::Result::Ok(())
        }
    }
    let data = Data {
        value: "Hello world!",
    };
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", data)) }),
            &"19\nHello world!\n19\n89\n",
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
#[oxiplate_inline(
    r#"
{{- value }}
{% if value == "Hello world!" -%}
    if
    {{_ value }}
    {%- let value = 19 %}
    {{_ value }}
{%- elseif value == "Goodbye world!" -%}
    elseif
    {{_ value }}
    {%- let value = 89 %}
    {{_ value }}
{%- else -%}
    else
    {{_ value }}
    {%- let value = 42 %}
    {{_ value }}
{%- endif %}
{{ value }}
"#
)]
struct ShadowIf {
    value: &'static str,
}
impl ::core::fmt::Display for ShadowIf {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        if self.value == "Hello world!" {
            oxiplate_formatter.write_str("if ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 19;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        } else if self.value == "Goodbye world!" {
            oxiplate_formatter.write_str("elseif ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 89;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        } else {
            oxiplate_formatter.write_str("else ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 42;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        }
        oxiplate_formatter.write_str("\n")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::shadow_if"]
#[doc(hidden)]
pub static shadow_if: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::shadow_if"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 86usize,
        start_col: 4usize,
        end_line: 86usize,
        end_col: 13usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(shadow_if()),
    ),
};
fn shadow_if() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    ShadowIf {
                        value: "Hello world!"
                    }
                ))
            }),
            &"Hello world!\nif Hello world! 19\nHello world!\n",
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
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    ShadowIf {
                        value: "Goodbye world!"
                    }
                ))
            }),
            &"Goodbye world!\nelseif Goodbye world! 89\nGoodbye world!\n",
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
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0}", ShadowIf { value: "foobar" }))
            }),
            &"foobar\nelse foobar 42\nfoobar\n",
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
#[oxiplate_inline(
    r#"
{{- value }}
{% for number in &numbers %}
    {{- value }}
    {{_ number }}
    {%- let value = 19 %}
    {%- let number = 89 %}
    {{_ value }}
    {{_ number }}
{% endfor %}
{{- value }}
"#
)]
struct ShadowFor {
    value: &'static str,
    numbers: Vec<usize>,
}
impl ::core::fmt::Display for ShadowFor {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        for number in &self.numbers {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(number)))?;
            let value = 19;
            let number = 89;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(number)))?;
            oxiplate_formatter.write_str("\n")?;
        }
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::shadow_for"]
#[doc(hidden)]
pub static shadow_for: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::shadow_for"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 132usize,
        start_col: 4usize,
        end_line: 132usize,
        end_col: 14usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(shadow_for()),
    ),
};
fn shadow_for() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    ShadowFor {
                        value: "Hello world!",
                        numbers: ::alloc::boxed::box_assume_init_into_vec_unsafe(
                            ::alloc::intrinsics::write_box_via_move(
                                ::alloc::boxed::Box::new_uninit(),
                                [1, 2, 3]
                            )
                        ),
                    }
                ))
            }),
            &"Hello world!\nHello world! 1 19 89\nHello world! 2 19 89\nHello world! 3 19 \
              89\nHello world!\n",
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
#[oxiplate_inline(
    r#"
{{- value }}
{% match number %}
{% case 19 %}
    {{- value }}
    {%- let value = 19 %}
    {{_ value }}
{% case value %}
    {{- value }}
    {%- let value = "Goodbye world!" %}
    {{_ value }}
{% endmatch %}
{{- value }}
"#
)]
struct ShadowMatch {
    value: &'static str,
    number: usize,
}
impl ::core::fmt::Display for ShadowMatch {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        match self.number {
            19 => {
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
                let value = 19;
                oxiplate_formatter.write_str(" ")?;
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
                oxiplate_formatter.write_str("\n")?;
            }
            value => {
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
                let value = "Goodbye world!";
                oxiplate_formatter.write_str(" ")?;
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
                oxiplate_formatter.write_str("\n")?;
            }
        }
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("\n")?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::shadow_match"]
#[doc(hidden)]
pub static shadow_match: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::shadow_match"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 169usize,
        start_col: 4usize,
        end_line: 169usize,
        end_col: 16usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(shadow_match()),
    ),
};
fn shadow_match() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    ShadowMatch {
                        value: "Hello world!",
                        number: 19
                    }
                ))
            }),
            &"Hello world!\nHello world! 19\nHello world!\n",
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
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    ShadowMatch {
                        value: "Hello world!",
                        number: 89
                    }
                ))
            }),
            &"Hello world!\n89 Goodbye world!\nHello world!\n",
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
#[oxiplate_inline(
    r#"{% extends "let.html.oxip" %}
{% block content %}
    {{- value }}
    {%- let value = 69 %}
    {{_ value _}}
    |
    {%_ parent _%}
    |
    {{_ value }}
{%- endblock %}
{% block footer %}
    {{- value }}
    {%- let value = 420 %}
    {{_ value _}}
    |
    {%_ parent _%}
    |
    {{_ value }}
{%- endblock %}
"#
)]
struct Extends {
    value: &'static str,
}
impl ::core::fmt::Display for Extends {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str("<!DOCTYPE html>\n<header>")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("</header>\n<main>")?;
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 69;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            oxiplate_formatter.write_str(" | ")?;
        }
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 19;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        }
        oxiplate_formatter.write_str(" | ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str(" ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("</main>\n")?;
        let value = 42;
        oxiplate_formatter.write_str("<footer>")?;
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 420;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            oxiplate_formatter.write_str(" | ")?;
        }
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            let value = 89;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        }
        oxiplate_formatter.write_str(" | ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str(" ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        oxiplate_formatter.write_str("</footer>\n")?;
        let _ =
            b"<!DOCTYPE html>\n<header>{{ value }}</header>\n<main>\n    {%- block content %}\n        {{- value }}\n        {%- let value = 19 %}\n        {{_ value }}\n    {%- endblock %}\n    {{_ value -}}\n</main>\n{% let value = 42 -%}\n<footer>\n    {%- block footer %}\n        {{- value }}\n        {%- let value = 89 %}\n        {{_ value }}\n    {%- endblock %}\n    {{_ value -}}\n</footer>\n";
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::extends"]
#[doc(hidden)]
pub static extends: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::extends"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 220usize,
        start_col: 4usize,
        end_line: 220usize,
        end_col: 11usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(extends()),
    ),
};
fn extends() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0}", Extends { value: "foo" }))
            }),
            &r#"<!DOCTYPE html>
<header>foo</header>
<main>foo 69 | foo 19 | foo foo</main>
<footer>foo 420 | 42 89 | foo 42</footer>
"#,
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
#[oxiplate_inline(r#"{% extends "let.html.oxip" %}"#)]
struct ExtendsDefault {
    value: &'static str,
}
impl ::core::fmt::Display for ExtendsDefault {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        oxiplate_formatter.write_str("<!DOCTYPE html>\n<header>")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("</header>\n<main>")?;
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
            let value = 19;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        }
        oxiplate_formatter.write_str(" ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(self.value)))?;
        oxiplate_formatter.write_str("</main>\n")?;
        let value = 42;
        oxiplate_formatter.write_str("<footer>")?;
        {
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
            let value = 89;
            oxiplate_formatter.write_str(" ")?;
            oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        }
        oxiplate_formatter.write_str(" ")?;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        oxiplate_formatter.write_str("</footer>\n")?;
        let _ =
            b"<!DOCTYPE html>\n<header>{{ value }}</header>\n<main>\n    {%- block content %}\n        {{- value }}\n        {%- let value = 19 %}\n        {{_ value }}\n    {%- endblock %}\n    {{_ value -}}\n</main>\n{% let value = 42 -%}\n<footer>\n    {%- block footer %}\n        {{- value }}\n        {%- let value = 89 %}\n        {{_ value }}\n    {%- endblock %}\n    {{_ value -}}\n</footer>\n";
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::extends_default"]
#[doc(hidden)]
pub static extends_default: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::extends_default"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 238usize,
        start_col: 4usize,
        end_line: 238usize,
        end_col: 19usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(extends_default()),
    ),
};
fn extends_default() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("{0}", ExtendsDefault { value: "foo" }))
            }),
            &r#"<!DOCTYPE html>
<header>foo</header>
<main>foo 19 foo</main>
<footer>42 89 42</footer>
"#,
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
struct DestructureData(usize);
#[oxiplate_inline(r#"{% let DestructureData(value) = value %}{{ value }}"#)]
struct Destructure {
    value: DestructureData,
}
impl ::core::fmt::Display for Destructure {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        let DestructureData(value) = self.value;
        oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(value)))?;
        ::core::result::Result::Ok(())
    }
}
extern crate test;
#[rustc_test_marker = "r#let::destructure"]
#[doc(hidden)]
pub static destructure: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("r#let::destructure"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/let.rs",
        start_line: 258usize,
        start_col: 4usize,
        end_line: 258usize,
        end_col: 15usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(destructure()),
    ),
};
fn destructure() {
    {
        match (
            &::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!(
                    "{0}",
                    Destructure {
                        value: DestructureData(19)
                    }
                ))
            }),
            &"19",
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
