use alloc::format;

use oxiplate_derive::Oxiplate;

#[test]
fn full() {
    #[derive(Oxiplate)]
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                content: "Content",
            }
        ),
        "<!DOCTYPE html><article><h1>Title</h1><p>Content</p></article>"
    );
}

#[test]
fn wrapper() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(wrapper from r#"<!DOCTYPE html>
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                content: "Content",
            }
        ),
        "<article><h1>Title</h1><p>Content</p></article>"
    );
}

#[test]
fn title() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(title from r#"<!DOCTYPE html>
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                content: "Content",
            }
        ),
        "<h1>Title</h1>"
    );
}

#[test]
fn content() {
    #[derive(Oxiplate)]
    #[oxiplate_inline(content from r#"<!DOCTYPE html>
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

    assert_eq!(
        format!(
            "{}",
            Data {
                title: "Title",
                content: "Content",
            }
        ),
        "<p>Content</p>"
    );
}
