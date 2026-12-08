use alloc::format;

use oxiplate_derive::Oxiplate;
extern crate test;
#[rustc_test_marker = "blocks::nested_extends::none"]
#[doc(hidden)]
pub static none: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::none"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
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
    #[oxiplate("block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("<!DOCTYPE html>\n<header>")?;
            oxiplate_formatter.write_str("Title: ")?;
            oxiplate_formatter.write_str("Subtitle")?;
            oxiplate_formatter.write_str("</header>\n<article>")?;
            oxiplate_formatter.write_str("Content ")?;
            oxiplate_formatter.write_str("Inner")?;
            oxiplate_formatter.write_str("</article>\n<footer>")?;
            oxiplate_formatter.write_str("Footer")?;
            oxiplate_formatter.write_str("</footer>\n")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"<!DOCTYPE html>\n<header>Title: Subtitle</header>\n<article>Content \
              Inner</article>\n<footer>Footer</footer>\n",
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
#[rustc_test_marker = "blocks::nested_extends::title"]
#[doc(hidden)]
pub static title: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::title"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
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
    #[oxiplate(title from "block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("Title: ")?;
            oxiplate_formatter.write_str("Subtitle")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"Title: Subtitle",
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
#[rustc_test_marker = "blocks::nested_extends::subtitle"]
#[doc(hidden)]
pub static subtitle: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::subtitle"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
        start_line: 28usize,
        start_col: 4usize,
        end_line: 28usize,
        end_col: 12usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(subtitle()),
    ),
};
fn subtitle() {
    #[oxiplate(subtitle from "block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("Subtitle")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"Subtitle",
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
#[rustc_test_marker = "blocks::nested_extends::content"]
#[doc(hidden)]
pub static content: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::content"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
        start_line: 37usize,
        start_col: 4usize,
        end_line: 37usize,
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
    #[oxiplate(content from "block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("Content ")?;
            oxiplate_formatter.write_str("Inner")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"Content Inner",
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
#[rustc_test_marker = "blocks::nested_extends::inner"]
#[doc(hidden)]
pub static inner: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::inner"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
        start_line: 46usize,
        start_col: 4usize,
        end_line: 46usize,
        end_col: 9usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(inner()),
    ),
};
fn inner() {
    #[oxiplate(inner from "block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("Inner")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"Inner",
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
#[rustc_test_marker = "blocks::nested_extends::footer"]
#[doc(hidden)]
pub static footer: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("blocks::nested_extends::footer"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "oxiplate-derive/tests/integration/blocks/nested_extends.rs",
        start_line: 55usize,
        start_col: 4usize,
        end_line: 55usize,
        end_col: 10usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::Unknown,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(footer()),
    ),
};
fn footer() {
    #[oxiplate(footer from "block/inner.html.oxip")]
    struct Data;
    impl ::core::fmt::Display for Data {
        fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            extern crate alloc;
            use ::core::fmt::Write as _;
            oxiplate_formatter.write_str("Footer")?;
            let _ =
                b"<!DOCTYPE html>\n<header>{% block title %}{% endblock %}</header>\n<article>{% block content %}{% endblock %}</article>\n<footer>{% block footer %}Footer{% endblock %}</footer>\n";
            let _ =
                b"{% extends \"block/layout.html.oxip\" %}\n\n{% block title -%}\n    Title:\n\n    {%_ block subtitle -%}\n        Subtitle\n    {%- endblock -%}\n{%- endblock %}\n";
            let _ =
                b"{% extends \"block/outer.html.oxip\" %}\n\n{% block content -%}\n    Content\n\n    {%_ block inner -%}\n        Inner\n    {%- endblock -%}\n{%- endblock %}\n";
            ::core::result::Result::Ok(())
        }
    }
    {
        match (
            &::alloc::__export::must_use({ ::alloc::fmt::format(format_args!("{0}", Data)) }),
            &"Footer",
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
