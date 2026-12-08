use alloc::format;

use oxiplate::Oxiplate;
#[oxiplate_inline(r#"{% include "extends.html.oxip" %}"#)]
struct Include {
    title: &'static str,
    message: &'static str,
}
impl ::core::fmt::Display for Include {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::oxiplate::Render::render_into(self, oxiplate_formatter)
    }
}
impl ::oxiplate::Render for Include {
    const ESTIMATED_LENGTH: usize = 55usize;
    #[inline]
    fn render_into<W: ::core::fmt::Write>(
        &self,
        oxiplate_formatter: &mut W,
    ) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        use ::oxiplate::private::{ToCowStr as _, WriteEscaped as _, WriteRaw as _};
        use ::oxiplate::{Escaper as _, TextHandler as _};
        oxiplate_formatter.write_str("<!DOCTYPE html>\n<title>")?;
        (&&::oxiplate::private::UnescapedTextWrapper::new(
            (&&::oxiplate::escapers::html::HtmlEscaper::build_text_handler(&(self.title)))
                .prepare_text_for_output(
                    &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
                ),
        ))
            .oxiplate_write_escaped(
                oxiplate_formatter,
                &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
            )?;
        oxiplate_formatter.write_str("</title>\n")?;
        oxiplate_formatter.write_str("<h1>")?;
        (&&::oxiplate::private::UnescapedTextWrapper::new(
            (&&::oxiplate::escapers::html::HtmlEscaper::build_text_handler(&(self.title)))
                .prepare_text_for_output(
                    &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
                ),
        ))
            .oxiplate_write_escaped(
                oxiplate_formatter,
                &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
            )?;
        oxiplate_formatter.write_str("</h1>\n  <p>")?;
        (&&::oxiplate::private::UnescapedTextWrapper::new(
            (&&::oxiplate::escapers::html::HtmlEscaper::build_text_handler(&(self.message)))
                .prepare_text_for_output(
                    &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
                ),
        ))
            .oxiplate_write_escaped(
                oxiplate_formatter,
                &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
            )?;
        oxiplate_formatter.write_str("</p>")?;
        oxiplate_formatter.write_str("\n")?;
        let _ = b"<!DOCTYPE html>\n<title>{{ title }}</title>\n{% block content -%}test{%- endblock %}\n";
        let _ = b"{% extends \"extends-wrapper.html.oxip\" %}\n{% block content -%}\n  <h1>{{ title }}</h1>\n  <p>{{ message }}</p>\n{%- endblock %}\n";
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
        source_file: "oxiplate/tests/integration/include.rs",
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
#[oxiplate_inline(r#"{% include "include-deep.html.oxip" %}"#)]
struct IncludeDeep {
    title: &'static str,
    message: &'static str,
}
impl ::core::fmt::Display for IncludeDeep {
    fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::oxiplate::Render::render_into(self, oxiplate_formatter)
    }
}
impl ::oxiplate::Render for IncludeDeep {
    const ESTIMATED_LENGTH: usize = 32usize;
    #[inline]
    fn render_into<W: ::core::fmt::Write>(
        &self,
        oxiplate_formatter: &mut W,
    ) -> ::core::fmt::Result {
        extern crate alloc;
        use ::core::fmt::Write as _;
        use ::oxiplate::private::{ToCowStr as _, WriteEscaped as _, WriteRaw as _};
        use ::oxiplate::{Escaper as _, TextHandler as _};
        oxiplate_formatter.write_str("<h1>")?;
        (&&::oxiplate::private::UnescapedTextWrapper::new(
            (&&::oxiplate::escapers::html::HtmlEscaper::build_text_handler(&(self.title)))
                .prepare_text_for_output(
                    &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
                ),
        ))
            .oxiplate_write_escaped(
                oxiplate_formatter,
                &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
            )?;
        oxiplate_formatter.write_str("</h1>\n")?;
        oxiplate_formatter.write_str("<p>foo</p>\n")?;
        let _ = b"<p>foo</p>\n";
        oxiplate_formatter.write_str("\n<p>")?;
        (&&::oxiplate::private::UnescapedTextWrapper::new(
            (&&::oxiplate::escapers::html::HtmlEscaper::build_text_handler(&(self.message)))
                .prepare_text_for_output(
                    &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
                ),
        ))
            .oxiplate_write_escaped(
                oxiplate_formatter,
                &<::oxiplate::escapers::html::HtmlEscaper as ::oxiplate::Escaper>::DEFAULT,
            )?;
        oxiplate_formatter.write_str("</p>\n")?;
        let _ =
            b"<h1>{{ title }}</h1>\n{% include \"include.html.oxip\" %}\n<p>{{ message }}</p>\n";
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
        source_file: "oxiplate/tests/integration/include.rs",
        start_line: 34usize,
        start_col: 4usize,
        end_line: 34usize,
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
