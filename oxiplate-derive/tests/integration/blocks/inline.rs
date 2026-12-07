use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn block_none() {
    #[derive(Oxiplate)]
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<!DOCTYPE html>\n<h1>Title</h1>\n<p>Content</p>\n"
    );
}

#[test]
fn block_title() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(title from r#"<!DOCTYPE html>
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<h1>Title</h1>"
    );
}

#[test]
fn block_content() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(content from r#"<!DOCTYPE html>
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                message: "Content",
            }
        ),
        "<p>Content</p>"
    );
}

#[test]
fn block_extends() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(content from r#"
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Oxiplate Example",
                message: "Hello world!",
            }
        ),
        "<h1>Oxiplate Example</h1>\n  <p>Hello world!</p>"
    );
}
