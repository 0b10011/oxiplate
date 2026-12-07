# Getting started

Include [Oxiplate](https://crates.io/crates/oxiplate) in your project:

```bash
cargo add oxiplate
```

> [!TIP]
> The `better-errors` feature is turned off by default
> because it depends on nightly-only features.
> However, error messages are vastly improved with this feature on,
> so make sure to turn it on during development at the very least.

Create a couple templates in the `/templates` directory:

```html:/templates/layout.html.oxip
<!DOCTYPE html>
<html>
    <head>
        <title>{{ title }} - {{ site_name }}</title>
    </head>
    <body>
        <header>
            <h1>{{ site_name }}</h1>
        </header>
        <main>
            {% block content %}{% endblock %}
        </main>
    </body>
</html>
```

```html:/templates/index.html.oxip
{% extends "layout.html.oxip" %}

{% block content %}
    <h1>{{ title }}</h1>
    <p>{{ message }}</p>
{% endblock %}
```

Build the template and output it:

```rust:/src/main.rs
use oxiplate::Oxiplate;

#[derive(Oxiplate)]
#[oxiplate = "index.html.oxip"]
struct Homepage {
    site_name: &'static str,
    title: &'static str,
    message: &'static str,
}

fn main() {
    let template = Homepage {
        site_name: "Oxiplate Documentation",
        title: "Oxiplate Example",
        message: "Hello world!",
    };

    print!("{}", template);
}
```

> [!TIP]
> `#[oxiplate = "..."]` and `#[oxiplate("...")]`
> can be used interchangeably.

Which should output something like:

```html
<!DOCTYPE html>
<html>
    <head>
        <title>Oxiplate Example - Oxiplate Documentation</title>
    </head>
    <body>
        <header>
            <h1>Oxiplate Documentation</h1>
        </header>
        <main>
    <h1>Oxiplate Example</h1>
    <p>Hello world!</p>
        </main>
    </body>
</html>
```

## Output a single fragment from a template

Blocks can be pulled from a template
by specifying that block name
on the `oxiplate` or `oxiplate_inline` attribute:

```diff
- #[oxiplate = "index.html.oxip"]
+ #[oxiplate = content from "index.html.oxip"]
```

Which should output just the `content` block from above:

```html
    <h1>Oxiplate Example</h1>
    <p>Hello world!</p>
```
