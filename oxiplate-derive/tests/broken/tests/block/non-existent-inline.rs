use oxiplate_derive::Oxiplate;

fn main() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(
        missing from r#"<!DOCTYPE html>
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

    print!(
        "{}",
        Data {
            title: "Title",
            content: "Content",
        }
    );
}
