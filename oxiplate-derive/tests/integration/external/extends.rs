use alloc::format;

use oxiplate_derive::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate = "extends.html.oxip"]
struct AbsoluteData {
    title: &'static str,
    message: &'static str,
}

#[test]
fn absolute() {
    let data = AbsoluteData {
        title: "Oxiplate Example",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Oxiplate Example</title>\n<h1>Oxiplate Example</h1>\n  <p>Hello \
         world!</p>\n"
    );
}

#[test]
fn absolute_2() {
    let data = AbsoluteData {
        title: "Oxiplate Example #2",
        message: "Goodbye world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Oxiplate Example #2</title>\n<h1>Oxiplate Example #2</h1>\n  \
         <p>Goodbye world!</p>\n"
    );
}

#[test]
fn attribute_list_vs_name_value() {
    #[derive(Oxiplate)]
    #[oxiplate("extends.html.oxip")]
    struct List {
        title: &'static str,
        message: &'static str,
    }

    #[derive(Oxiplate)]
    #[oxiplate = "extends.html.oxip"]
    struct NameValue {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            List {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        r"<!DOCTYPE html>
<title>Oxiplate Example</title>
<h1>Oxiplate Example</h1>
  <p>Hello world!</p>
",
        "List did not generate correct HTML"
    );

    assert_eq!(
        format!(
            "{}",
            List {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        format!(
            "{}",
            NameValue {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        "List does not equal NameValue"
    );
}

#[derive(Oxiplate)]
#[oxiplate_inline(
    r#"{#- Should be ignored -#}
{% extends "extends-wrapper.html.oxip" %}
{#- Should be ignored -#}
{% block content -%}
    {#- Should be ignored -#}
    <p>{{ message }}</p>
    {#- Should be ignored -#}
    {%- parent %}
    {#- Should be ignored -#}
{%- endblock %}
{#- Should be ignored -#}
"#
)]
struct Comments {
    title: &'static str,
    message: &'static str,
}

#[test]
fn comments() {
    let data = Comments {
        title: "Comments",
        message: "Comments are fine anywhere",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Comments</title>\n<p>Comments are fine anywhere</p>test\n"
    );
}

#[derive(Oxiplate)]
#[oxiplate_inline(
    r#"{% extends "extends-wrapper.html.oxip" %}
{% block content -%}
    <p>{{ message }}</p>
    {%- parent %}
{%- endblock %}
"#
)]
struct Prefix {
    title: &'static str,
    message: &'static str,
}

#[test]
fn prefix() {
    let data = Prefix {
        title: "Prefixed block",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Prefixed block</title>\n<p>Hello world!</p>test\n"
    );
}

#[derive(Oxiplate)]
#[oxiplate_inline(
    r#"{% extends "extends-wrapper.html.oxip" %}
{% block content -%}
    <p>{{ message }}</p>
{%- endblock %}
"#
)]
struct Replace {
    title: &'static str,
    message: &'static str,
}

#[test]
fn replace() {
    let data = Replace {
        title: "Replaced block",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Replaced block</title>\n<p>Hello world!</p>\n"
    );
}

#[derive(Oxiplate)]
#[oxiplate_inline(
    r#"{% extends "extends-wrapper.html.oxip" %}
{% block content -%}
    {% parent -%}
    <p>{{ message }}</p>
{%- endblock %}
"#
)]
struct Suffix {
    title: &'static str,
    message: &'static str,
}

#[test]
fn suffix() {
    let data = Suffix {
        title: "Suffixed block",
        message: "Hello world!",
    };

    assert_eq!(
        format!("{}", data),
        "<!DOCTYPE html>\n<title>Suffixed block</title>\ntest<p>Hello world!</p>\n"
    );
}

#[test]
fn named_endblock() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(
        r#"{% extends "extends-wrapper.html.oxip" %}
{% block content -%}
    <p>{{ message }}</p>
    {%- parent -%}
    <p>{{ message }}</p>
{%- endblock content %}
"#
    )]
    struct Data {
        title: &'static str,
        message: &'static str,
    }

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Suffixed block",
                message: "Hello world!",
            }
        ),
        "<!DOCTYPE html>\n<title>Suffixed block</title>\n<p>Hello world!</p>test<p>Hello \
         world!</p>\n"
    );
}
