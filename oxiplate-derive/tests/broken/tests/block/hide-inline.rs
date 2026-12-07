use oxiplate_derive::Oxiplate;

fn main() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(oxiplate_hide_content from r#"<!DOCTYPE html>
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

    print!(
        "{}",
        Data {
            title: "Title",
            message: "Content",
        }
    );
}
