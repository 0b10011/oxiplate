#![cfg_attr(feature = "better-internal-errors", feature(proc_macro_diagnostic))]
#![cfg_attr(feature = "external-template-spans", feature(proc_macro_expand))]
#![cfg_attr(all(coverage_nightly, test), feature(coverage_attribute))]
#![doc(issue_tracker_base_url = "https://github.com/0b10011/Oxiplate/issues/")]
#![doc(test(no_crate_inject))]
#![doc(test(attr(deny(warnings))))]
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod config;
mod parser;
mod source;
mod state;
mod template;
mod tokenizer;

use std::collections::{HashMap, VecDeque};
#[cfg(not(feature = "external-template-spans"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{ToTokens, TokenStreamExt, quote, quote_spanned};
use syn::parse::Parse;
use syn::spanned::Spanned;
use syn::token::Colon;
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprLit, Ident, Lit, LitStr, MetaList, MetaNameValue,
};

use self::config::{EscaperGroup, OptimizedRenderer};
pub(crate) use self::source::Source;
use self::source::SourceOwned;
pub(crate) use self::state::State;
use self::state::{BlockToOutputStatus, Fields, build_config};
use self::template::{EstimatedLength, TokenSlice, parse, tokens_and_eof};

type BuiltTokens = (proc_macro2::TokenStream, EstimatedLength);

/// Derives the `::std::fmt::Display` implementation for a template's struct.
///
/// # Usage
///
/// See the [getting started docs](https://0b10011.io/oxiplate/getting-started.html) for more information.
///
/// ```
/// # use oxiplate_derive::Oxiplate;
/// #[derive(Oxiplate)]
/// #[oxiplate = "example.html.oxip"]
/// struct Homepage {
///     // ...
/// #    site_name: &'static str,
/// #    title: &'static str,
/// #    message: &'static str,
/// }
///
/// fn main() {
///     let homepage = Homepage {
///         // ...
/// #        site_name: "Oxiplate Documentation",
/// #        title: "Derive Macro Description",
/// #        message: "Hello world!",
///     };
///     print!("{}", homepage);
/// }
/// ```
///
/// or:
///
/// ```
/// # use oxiplate_derive::Oxiplate;
/// #[derive(Oxiplate)]
/// #[oxiplate_inline(
///     "{-}
/// <!DOCTYPE html>
/// <title>{{ title }} - {{ site_name }}</title>
/// <h1>{{ title }}</h1>
/// <p>{{ message }}</p>
/// "
/// )]
/// struct Homepage {
///     // ...
/// #    site_name: &'static str,
/// #    title: &'static str,
/// #    message: &'static str,
/// }
///
/// fn main() {
///     let homepage = Homepage {
///         // ...
/// #        site_name: "Oxiplate Documentation",
/// #        title: "Derive Macro Description",
/// #        message: "Hello world!",
///     };
///     print!("{}", homepage);
/// }
/// ```
#[proc_macro_derive(
    Oxiplate,
    attributes(oxiplate, oxiplate_inline, oxiplate_extends, oxiplate_include)
)]
pub fn oxiplate(input: TokenStream) -> TokenStream {
    #[cfg(feature = "_unreachable")]
    let input = {
        // Compare tokens as a string to avoid having to parse unnecessarily.
        if input.to_string()
            == r#"#[oxiplate_inline("hello world")] struct UnreachableUnparseableInput;"#
        {
            // Unparseable code that would otherwise fail before reaching this point.
            quote! { struct 19foo; }.into()
        } else {
            input
        }
    };

    oxiplate_internal(input, &VecDeque::from([&HashMap::new()])).0
}

/// Internal derive function that allows for block token streams to be passed in.
pub(crate) fn oxiplate_internal(
    input: TokenStream,
    blocks: &VecDeque<&HashMap<&str, (BuiltTokens, Option<BuiltTokens>)>>,
) -> (TokenStream, EstimatedLength, BlockToOutputStatus) {
    let input = match syn::parse(input) {
        Ok(input) => input,
        Err(err) => {
            return (
                err.to_compile_error().into(),
                EstimatedLength::new(0),
                BlockToOutputStatus::Found,
            );
        }
    };
    parse_input(&input, blocks)
}

/// Parses the template information from the attributes
/// and data information from the associated struct.
/// Returns the token stream for the `::std::fmt::Display` implementation for the struct.
fn parse_input(
    input: &DeriveInput,
    blocks: &VecDeque<&HashMap<&str, (BuiltTokens, Option<BuiltTokens>)>>,
) -> (TokenStream, EstimatedLength, BlockToOutputStatus) {
    let DeriveInput {
        ident, generics, ..
    } = &input;

    let (
        mut template,
        estimated_length,
        content_type,
        template_type,
        optimized_renderer,
        block_to_output_status,
    ): (
        proc_macro2::TokenStream,
        EstimatedLength,
        ContentType,
        TemplateType,
        OptimizedRenderer,
        BlockToOutputStatus,
    ) = match parse_template_and_data(input, blocks) {
        Ok(data) => data,
        Err((err, template_type, optimized_renderer)) => (
            err.to_compile_error(),
            EstimatedLength::new(0),
            ContentType::new(
                LitStr::new("text/plain; charset=utf-8", Span::call_site()).into_token_stream(),
            ),
            template_type.unwrap_or(TemplateType::Inline),
            optimized_renderer,
            BlockToOutputStatus::Found,
        ),
    };

    // Append compile error if block to output is missing
    // and that error should't be tracked/reported
    // in the parent template instead.
    match (&template_type, &block_to_output_status) {
        (TemplateType::Extends, _) | (_, BlockToOutputStatus::Found) => (),
        (_, BlockToOutputStatus::Missing(span)) => {
            let span = *span;
            template.append_all(quote_spanned! {span=>
                compile_error!("Block to output is not found in this template or any templates it extends.");
            });
        }
    }

    // Internally, the template is used directly instead of via `Display`/`Render`.
    if let TemplateType::Extends | TemplateType::Include = template_type {
        return (template.into(), estimated_length, block_to_output_status);
    }

    let where_clause = &generics.where_clause;
    let expanded = if *optimized_renderer {
        #[cfg(not(feature = "_oxiplate"))]
        let _ = content_type;
        #[cfg(not(feature = "_oxiplate"))]
        quote! {
            compile_error!(
                "`optimized_renderer` config option specified in `/oxiplate.toml` is only available when using `oxiplate`. It looks like `oxiplate-derive` is being used directly instead."
            );
            impl #generics ::core::fmt::Display for #ident #generics #where_clause {
                fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    extern crate alloc;

                    use ::core::fmt::Write as _;

                    #template

                    ::core::result::Result::Ok(())
                }
            }
        }

        #[cfg(feature = "_oxiplate")]
        quote! {
            impl #generics ::core::fmt::Display for #ident #generics #where_clause {
                fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::oxiplate::Render::render_into(self, oxiplate_formatter)
                }
            }
            impl #generics ::oxiplate::Render for #ident #generics #where_clause {
                const ESTIMATED_LENGTH: usize = #estimated_length;

                #[inline]
                fn render_into<W: ::core::fmt::Write>(&self, oxiplate_formatter: &mut W) -> ::core::fmt::Result {
                    extern crate alloc;

                    use ::core::fmt::Write as _;
                    use ::oxiplate::{Escaper as _, TextHandler as _};
                    use ::oxiplate::private::{ToCowStr as _, WriteRaw as _, WriteEscaped as _};

                    #template

                    ::core::result::Result::Ok(())
                }

                #[inline]
                fn content_type(&self) -> &'static str {
                    #content_type
                }
            }
        }
    } else {
        quote! {
            impl #generics ::core::fmt::Display for #ident #generics #where_clause {
                fn fmt(&self, oxiplate_formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    extern crate alloc;

                    use ::core::fmt::Write as _;

                    #template

                    ::core::result::Result::Ok(())
                }
            }
        }
    };

    (
        TokenStream::from(expanded),
        estimated_length,
        block_to_output_status,
    )
}

type ParsedTemplate = (
    proc_macro2::TokenStream,
    EstimatedLength,
    ContentType,
    TemplateType,
    OptimizedRenderer,
    BlockToOutputStatus,
);

fn parse_template_and_data(
    input: &DeriveInput,
    blocks: &VecDeque<&HashMap<&str, (BuiltTokens, Option<BuiltTokens>)>>,
) -> Result<ParsedTemplate, (syn::Error, Option<TemplateType>, OptimizedRenderer)> {
    // Build the shared config from the `oxiplate.toml` file.
    let config =
        build_config(input).map_err(|(err, optimized_renderer)| (err, None, optimized_renderer))?;

    let DeriveInput {
        attrs, ident, data, ..
    } = &input;

    // Ensure the data is a struct and extract field names
    let fields = match data {
        Data::Struct(struct_item) => {
            let mut fields = Vec::with_capacity(
                struct_item
                    .fields
                    .iter()
                    .filter(|field| field.ident.is_some())
                    .count(),
            );
            for field in &struct_item.fields {
                if let Some(ref ident) = field.ident {
                    fields.push(ident.to_string());
                }
            }
            fields
        }
        _ => {
            return Err((
                syn::Error::new(input.span(), "Expected a struct"),
                None,
                config.optimized_renderer,
            ));
        }
    };

    let (attr, template_type) = parse_template_type(attrs, ident.span())
        .map_err(|err: syn::Error| (err, None, config.optimized_renderer.clone()))?;

    let optimized_renderer = config.optimized_renderer.clone();

    let mut state = State::new(Fields::from(fields), config, blocks);

    if matches!(template_type, TemplateType::Include) {
        state.push_scope(state::Scope::Shared);
    }

    let parsed_tokens = parse_source_tokens(attr, &template_type, &mut state);
    let (template, estimated_length): BuiltTokens = process_parsed_tokens(
        parsed_tokens,
        &mut state,
        #[cfg(feature = "_oxiplate")]
        &template_type,
    )
    .map_err(|err: syn::Error| (err, Some(template_type.clone()), optimized_renderer.clone()))?;

    let escaper_group: Option<EscaperGroup> =
        if let Some((_, ref escaper_group)) = state.default_escaper_group {
            Some(escaper_group.to_owned())
        } else if let Some((_, ref escaper_group)) = state.inferred_escaper_group {
            Some(escaper_group.to_owned())
        } else if let Some(ref escaper_group_name) = state.config.fallback_escaper_group {
            state
                .config
                .escaper_groups
                .get(escaper_group_name.as_str())
                .cloned()
        } else {
            None
        };

    let content_type = if let Some(escaper_group) = escaper_group {
        if let Ok(escaper_group_literal) =
            syn::LitStr::new(&escaper_group.escaper, Span::call_site()).parse::<syn::Path>()
        {
            ContentType::new(
                quote! { <#escaper_group_literal as ::oxiplate::Escaper> :: CONTENT_TYPE },
            )
        } else {
            ContentType::new(
                LitStr::new("text/plain; charset=utf-8", Span::call_site()).into_token_stream(),
            )
        }
    } else {
        ContentType::new(
            LitStr::new("text/plain; charset=utf-8", Span::call_site()).into_token_stream(),
        )
    };

    Ok((
        template,
        estimated_length,
        content_type,
        template_type,
        optimized_renderer,
        state.block_to_output_status(),
    ))
}

struct ParsedTokens {
    /// Default escaper group, if any.
    escaper_group_name: Option<String>,

    /// Span pointing to the path,
    /// or code for inline templates,
    /// in the attribute.
    span: Span,

    /// Tokens for the template code.
    ///
    /// - Inline: `"template"`
    /// - External with spans: `include_str!(path)`
    /// - External without spans: `"template"`
    code: proc_macro2::TokenStream,

    /// Tokens to include external template when spans are turned off.
    include: Option<proc_macro2::TokenStream>,

    /// Block to display content from.
    block: Option<Ident>,

    /// Path to external template, if any.
    path: Option<PathBuf>,
}

fn process_parsed_tokens<'a: 'b, 'b>(
    parsed_tokens: Result<ParsedTokens, ParsedEscaperError>,
    state: &'b mut State<'a>,
    #[cfg(feature = "_oxiplate")] template_type: &TemplateType,
) -> Result<BuiltTokens, syn::Error> {
    match parsed_tokens {
        #[cfg(feature = "_oxiplate")]
        Err(ParsedEscaperError::EscaperNotFound((escaper, span))) => {
            let mut available_escaper_groups = state
                .config
                .escaper_groups
                .keys()
                .map(|key| &**key)
                .collect::<Vec<&str>>();
            available_escaper_groups.sort_unstable();
            let available_escaper_groups = available_escaper_groups.join(", ");
            let template = match template_type {
                TemplateType::Path | TemplateType::Extends | TemplateType::Include => {
                    internal_error!(
                        span.unwrap(),
                        "Unregistered file extension causing `EscaperNotFound` error",
                        .help(format!("Extension found: {escaper}"))
                        .help(format!("Registered escaper groups: {available_escaper_groups}"))
                    );
                }
                TemplateType::Inline => {
                    let available_escaper_groups = LitStr::new(&available_escaper_groups, span);
                    quote_spanned! {span=> compile_error!(concat!("The specified escaper group `", #escaper, "` is not registered in `/oxiplate.toml`. Registered escaper groups: ", #available_escaper_groups)); }
                }
            };
            Ok((template, EstimatedLength::new(0)))
        }
        Err(ParsedEscaperError::ParseError(compile_error)) => {
            Ok((compile_error, EstimatedLength::new(0)))
        }
        Ok(ParsedTokens {
            span,
            code: input,
            include,
            block,
            path: origin,
            escaper_group_name: inferred_escaper_group_name,
        }) => {
            let code = parse_code_literal(
                &input.into(),
                #[cfg(feature = "external-template-spans")]
                span,
            )?;

            if let Some(block) = block {
                state.set_block_to_output(block);
            }

            if let Some(inferred_escaper_group_name) = &inferred_escaper_group_name {
                state.inferred_escaper_group = Some((
                    inferred_escaper_group_name.to_owned(),
                    state
                        .config
                        .escaper_groups
                        .get(inferred_escaper_group_name)
                        .expect("Escaper group should have already been checked for existence")
                        .clone(),
                ));
            }

            // Build the source.
            let owned_source = SourceOwned::new(&code, span, origin);
            let source = Source::new(&owned_source);
            let (tokens, eof) = tokens_and_eof(source);
            let tokens = TokenSlice::new(&tokens, &eof);

            // Build the `::std::fmt::Display` implementation for the struct.
            // (This is where the template is actually parsed.)
            Ok(parse(state, tokens, include))
        }
    }
}

#[derive(Clone)]
enum TemplateType {
    Path,
    Inline,
    Extends,
    Include,
}

struct ContentType(proc_macro2::TokenStream);

impl ContentType {
    pub(crate) fn new(content_type: proc_macro2::TokenStream) -> Self {
        Self(content_type)
    }
}

impl ToTokens for ContentType {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.append_all(self.0.clone());
    }
}

/// Parse the attributes to figure out what type of template this struct references.
fn parse_template_type(
    attrs: &Vec<Attribute>,
    span: Span,
) -> Result<(&Attribute, TemplateType), syn::Error> {
    for attr in attrs {
        let path = attr.path();
        let template_type = if path.is_ident("oxiplate_inline") {
            TemplateType::Inline
        } else if path.is_ident("oxiplate_extends") {
            TemplateType::Extends
        } else if path.is_ident("oxiplate_include") {
            TemplateType::Include
        } else if path.is_ident("oxiplate") {
            TemplateType::Path
        } else {
            continue;
        };

        return Ok((attr, template_type));
    }

    Err(syn::Error::new(
        span,
        r#"Expected an attribute named `oxiplate_inline` or `oxiplate` to specify the template:
External: #[oxiplate = "path/to/template/from/templates/directory.html.oxip"]
Internal: #[oxiplate_inline(html: "{{ your_var }}")]"#,
    ))
}

fn parse_code_literal(
    input: &TokenStream,
    #[cfg(feature = "external-template-spans")] span: Span,
) -> Result<LitStr, syn::Error> {
    // Expand macros
    #[cfg(feature = "external-template-spans")]
    let Ok(input) = input.expand_expr() else {
        return Err(syn::Error::new(
            span,
            r#"Must provide either an external or internal template:
External: #[oxiplate = "path/to/template/from/templates/directory.html.oxip"]
Internal: #[oxiplate_inline(html: "{{ your_var }}")]"#,
        ));
    };

    #[cfg(not(feature = "external-template-spans"))]
    let input = input.clone();

    // Parse the string and token out of the expanded expression
    let parser = |input: syn::parse::ParseStream| input.parse::<LitStr>();
    let code = syn::parse::Parser::parse(parser, input)?;
    Ok(code)
}

/// An inline template.
struct Template {
    escaper_group: Option<Ident>,
    block: Option<Ident>,
    #[expect(clippy::struct_field_names)]
    template: Expr,
}

impl Parse for Template {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let escaper_group = if input.peek(Ident) && input.peek2(Colon) {
            let (escaper_group, _colon) = (input.parse::<Ident>()?, input.parse::<Colon>()?);

            Some(escaper_group)
        } else {
            None
        };

        let block = if input.peek(Ident) {
            if !input.peek2(Ident) {
                // Parse known ident
                // so `input.span()` points to the unexpected token.
                let _ = input.parse::<Ident>()?;
                return syn::Result::Err(syn::Error::new(
                    input.span(),
                    if escaper_group.is_none() {
                        "Expected `:` after escaper group or `from` after block name"
                    } else {
                        "Expected `from` after block name"
                    },
                ));
            }

            let (block, from) = (input.parse::<Ident>()?, input.parse::<Ident>()?);
            if from.to_string().as_str() != "from" {
                return syn::Result::Err(syn::Error::new(
                    from.span(),
                    if escaper_group.is_none() {
                        "Expected `from` after block name or `:` after escaper group"
                    } else {
                        "Expected `from` after block name"
                    },
                ));
            }

            Some(block)
        } else {
            None
        };

        let template = input.parse::<Expr>()?;

        Ok(Self {
            escaper_group,
            block,
            template,
        })
    }
}

#[cfg_attr(not(feature = "external-template-spans"), derive(Debug))]
enum ParsedEscaperError {
    #[cfg(feature = "_oxiplate")]
    EscaperNotFound((String, Span)),
    ParseError(proc_macro2::TokenStream),
}

fn parse_source_tokens(
    attr: &Attribute,
    template_type: &TemplateType,
    state: &mut State,
) -> Result<ParsedTokens, ParsedEscaperError> {
    match &attr.meta {
        syn::Meta::Path(_path) => {
            let span = attr.span();

            Err(ParsedEscaperError::ParseError(quote_spanned! {span=>
                compile_error!(r#"Must provide either an external or internal template:
External: #[oxiplate = "path/to/template/from/templates/directory.txt.oxip"]
Internal: #[oxiplate_inline(html: "{{ your_var }}")]"#);
            }))
        }
        syn::Meta::List(MetaList {
            path: _,
            delimiter: _,
            tokens,
        }) => match syn::parse2::<Template>(tokens.clone()) {
            Ok(Template {
                escaper_group,
                block,
                template,
            }) => parse_source_tokens_from_template(
                attr,
                template_type,
                escaper_group,
                block,
                &template,
                state,
            ),
            Err(error) => {
                let span = error.span();
                let compile_error = error.to_compile_error();
                Err(ParsedEscaperError::ParseError(quote_spanned! {span=>
                    compile_error!("Failed to parse inline template. Should look something like:\n#[oxiplate_inline(html: \"{{ your_var }}\")]");
                    #compile_error
                }))
            }
        },
        syn::Meta::NameValue(MetaNameValue {
            path: _,
            eq_token: _,
            value: template,
        }) => parse_source_tokens_from_template(attr, template_type, None, None, template, state),
    }
}

fn parse_source_tokens_from_template(
    attr: &Attribute,
    template_type: &TemplateType,
    escaper_group: Option<Ident>,
    block: Option<Ident>,
    template: &Expr,
    state: &mut State,
) -> Result<ParsedTokens, ParsedEscaperError> {
    let span = template.span();

    if !matches!(template_type, TemplateType::Include) {
        if let Some(ref block) = block {
            if block == "oxiplate_hide_content" {
                let span = block.span();
                return Err(ParsedEscaperError::ParseError(quote_spanned! {span=>
                    compile_error!(
                        "`oxiplate_hide_content` is reserved for internal Oxiplate use only"
                    );
                }));
            }
        }
    }

    match template_type {
        TemplateType::Inline => Ok(ParsedTokens {
            span,
            code: quote::quote_spanned! {span=> #template },
            include: None,
            block,
            path: None,
            escaper_group_name: parse_escaper_group_name(escaper_group, template_type, state)?,
        }),
        TemplateType::Path | TemplateType::Extends | TemplateType::Include => {
            let _ = parse_escaper_group_name(escaper_group, template_type, state)?;

            let Expr::Lit(ExprLit {
                attrs: _,
                lit: Lit::Str(relative_path),
            }) = template
            else {
                let attr_span = attr.span();
                return Err(ParsedEscaperError::ParseError(quote_spanned! {attr_span=>
                    compile_error!("Incorrect syntax for external template. Should look something like:\n#[oxiplate = \"/path/to/template/from/templates/directory.txt.oxip\"]");
                }));
            };

            let span = relative_path.span();
            let absolute_path = template_path(relative_path, span)?;

            let escaper_group_name: Option<String> =
                infer_escaper_group_name_from_path(&absolute_path, span, state)?;
            let path_literal = syn::LitStr::new(&absolute_path.to_string_lossy(), span);

            #[cfg(feature = "external-template-spans")]
            let (code, include) = { (quote_spanned! {span=> include_str!(#path_literal) }, None) };

            #[cfg(not(feature = "external-template-spans"))]
            let (code, include) = {
                let template_string = fs::read_to_string(&absolute_path).expect(
                    "Template has already been checked to exist; perhaps a permissions issue?",
                );

                (
                    quote_spanned! {span=> #template_string },
                    // Include file to ensure rustc is aware it affects compilation.
                    // Immediately discard because the contents are unneeded.
                    // Include bytes instead of str to avoid unnecessary overhead.
                    Some(quote_spanned! {span=>
                        let _ = include_bytes!(#path_literal);
                    }),
                )
            };

            Ok(ParsedTokens {
                span,
                code,
                include,
                block,
                path: Some(absolute_path),
                escaper_group_name,
            })
        }
    }
}

/// Parse escaper group name from identifier
/// and ensure it's a valid escaper group.
fn parse_escaper_group_name(
    escaper_group: Option<Ident>,
    template_type: &TemplateType,
    #[cfg_attr(not(feature = "_oxiplate"), expect(unused_variables))] state: &mut State,
) -> Result<Option<String>, ParsedEscaperError> {
    if let Some(escaper_group) = escaper_group {
        match template_type {
            #[cfg(feature = "_oxiplate")]
            TemplateType::Inline => (),
            #[cfg(not(feature = "_oxiplate"))]
            TemplateType::Inline => {
                let span = escaper_group.span();
                Err(ParsedEscaperError::ParseError(quote_spanned! {span=>
                    compile_error!(
                        "Escaping requires the `oxiplate` library, but you appear to be using `oxiplate-derive` directly. Replacing `oxiplate-derive` with `oxiplate` in the dependencies should fix this issue, although you may need to turn off some default features if you want it to work the same way."
                    );
                }))
            }
            #[cfg_attr(not(feature = "_oxiplate"), expect(clippy::needless_return))]
            TemplateType::Path => {
                let span = escaper_group.span();
                return Err(ParsedEscaperError::ParseError(quote_spanned! {span=>
                    compile_error!(
                        "Escaper group cannot be specified on the attribute for an external template. Set the default escaper for the extension in `/oxiplate.toml` or specify it in the template with `{% default_escaper_group GROUP %}`. Or did you mean to use `oxiplate_inline(...)` instead of `oxiplate(...)`?"
                    );
                }));
            }
            TemplateType::Extends => internal_error!(
                escaper_group.span().unwrap(),
                "Internal Oxiplate error: Escaper group cannot be specified on the attribute for \
                 `oxiplate_extends`."
            ),
            TemplateType::Include => internal_error!(
                escaper_group.span().unwrap(),
                "Internal Oxiplate error: Escaper group cannot be specified on the attribute for \
                 `oxiplate_include`."
            ),
        }

        #[cfg(feature = "_oxiplate")]
        {
            let escaper_group_name = escaper_group.to_string();
            if state
                .config
                .escaper_groups
                .contains_key(&escaper_group_name)
            {
                Ok(Some(escaper_group_name))
            } else {
                Err(ParsedEscaperError::EscaperNotFound((
                    escaper_group_name,
                    escaper_group.span(),
                )))
            }
        }
    } else {
        Ok(None)
    }
}

// Infer the escaper from the template's file extension.
// Only works when using `oxiplate` rather than `oxiplate-derive` directly.
#[cfg(not(feature = "_oxiplate"))]
#[expect(clippy::unnecessary_wraps)]
fn infer_escaper_group_name_from_path(
    _full_path: &Path,
    _span: Span,
    _state: &mut State,
) -> Result<Option<String>, ParsedEscaperError> {
    Ok(None)
}

// Infer the escaper from the template's file extension.
// Only works when using `oxiplate` rather than `oxiplate-derive` directly.
#[cfg(feature = "_oxiplate")]
#[cfg_attr(not(feature = "_unreachable"), expect(clippy::unnecessary_wraps))]
fn infer_escaper_group_name_from_path(
    full_path: &Path,
    #[cfg_attr(not(feature = "_unreachable"), expect(unused_variables))] span: Span,
    state: &mut State,
) -> Result<Option<String>, ParsedEscaperError> {
    if !*state.config.infer_escaper_group_from_file_extension {
        return Ok(None);
    }

    // Get the template's file extension,
    // but ignore `.oxip`.
    let path_value = full_path.to_string_lossy();
    let mut extensions = path_value.split('.');
    let mut extension = extensions.next_back();
    if extension == Some("oxip") {
        extension = extensions.next_back();
    }

    // `raw` is a special keyword that should be ignored.
    if extension == Some("raw") {
        extension = None;
    }

    // Set the inferred escaper group if the extension mapped to one.
    let Some(extension) = extension else {
        return Ok(None);
    };

    if !state.config.escaper_groups.contains_key(extension) {
        // `None` will normally be returned for the escaper,
        // but there's a match arm that is unreachable because of it.
        #[cfg(feature = "_unreachable")]
        return Err(ParsedEscaperError::EscaperNotFound((
            extension.to_string(),
            span,
        )));

        #[cfg(not(feature = "_unreachable"))]
        return Ok(None);
    }

    Ok(Some(extension.to_owned()))
}

/// Build the absolute template directory
/// from the package's directory and provided relative template directory.
fn templates_dir(span: Span) -> Result<PathBuf, ParsedEscaperError> {
    let default_template_dir = String::from("templates");

    let (specified_templates_dir, using_default_template_dir) =
        if let Ok(templates_dir) = ::std::env::var("OXIP_TEMPLATE_DIR") {
            (templates_dir, false)
        } else {
            (default_template_dir, true)
        };
    let root = PathBuf::from(
        ::std::env::var("CARGO_MANIFEST_DIR_OVERRIDE")
            .or(::std::env::var("CARGO_MANIFEST_DIR"))
            .expect("`CARGO_MANIFEST_DIR` should be present"),
    );

    // Path::join() doesn't play well with absolute paths (for our use case).
    root
        .append_path(&specified_templates_dir, false)
        .map_err(|err| -> ParsedEscaperError {
            match err {
                AppendPathError::DoesNotExist(path_buf) => {
                    let path_buf = path_buf.to_string_lossy();
                    ParsedEscaperError::ParseError(quote_spanned! {span=>
                        compile_error!(concat!("Template directory `", #path_buf, "` not found."));
                    })
                },
                AppendPathError::IsSymlink(path_buf) => {
                    let path_buf = path_buf.to_string_lossy();
                    ParsedEscaperError::ParseError(quote_spanned! {span=>
                        compile_error!(concat!("Template directory `", #path_buf, "` cannot be a symlink."));
                    })
                },
                AppendPathError::CanonicalizeError(path_buf, error) => {
                    unreachable!(
                        "Failed to normalize template directory `{}` ({}). Original error: {error}",
                        path_buf.to_string_lossy(),
                        if using_default_template_dir { "default" } else { "`OXIP_TEMPLATE_DIR` environment variable" },
                    );
                },
                AppendPathError::PrefixNotPresent { prefix, final_path } => {
                    #[cfg(feature = "_unreachable")]
                    let using_default_template_dir = true;

                    if using_default_template_dir {
                        let _ = prefix;
                        let _ = final_path;
                        unreachable!(
                            "`default_template_dir` variable in `oxiplate-derive` code must be a relative \
                            path; example: 'templates' instead of '/templates'. Provided: {specified_templates_dir}",
                        );
                    }

                    let prefix = prefix.to_string_lossy();
                    let final_path = final_path.to_string_lossy();
                    ParsedEscaperError::ParseError(quote_spanned! {span=>
                        compile_error!(concat!(
                            "`OXIP_TEMPLATE_DIR` environment variable must be a relative path that resolves under `",
                            #prefix,
                            "`; example: 'templates' instead of '/templates'. Provided: ",
                            #final_path
                        ));
                    })
                },
                AppendPathError::NotDirectory(path_buf) => {
                    let path_buf = path_buf.to_string_lossy();
                    ParsedEscaperError::ParseError(quote_spanned! {span=>
                        compile_error!(concat!("Template directory `", #path_buf, "` was not a directory."));
                    })
                },
                AppendPathError::NotFile(_path_buf) => unreachable!("Directory is expected, not a file"),
            }
        })
}

/// Build the template path.
fn template_path(path: &LitStr, attr_span: Span) -> Result<PathBuf, ParsedEscaperError> {
    let templates_dir = templates_dir(attr_span)?;

    // Path::join() doesn't play well with absolute paths (for our use case).
    let span = path.span();

    templates_dir
            .append_path(path.value(), true)
            .map_err(|err| -> ParsedEscaperError {
                match err {
                    AppendPathError::DoesNotExist(path_buf) => {
                        let path_buf = path_buf.to_string_lossy();
                        ParsedEscaperError::ParseError(quote_spanned! {span=>
                            compile_error!(concat!("Path does not exist: `", #path_buf, "`"));
                        })
                    },
                    AppendPathError::IsSymlink(path_buf) => {
                        let path_buf = path_buf.to_string_lossy();
                        ParsedEscaperError::ParseError(quote_spanned! {span=>
                            compile_error!(concat!("Symlinks are not allowed for template paths: `", #path_buf, "`"));
                        })
                    },
                    AppendPathError::CanonicalizeError(path_buf, error) => {
                        let path_buf = path_buf.to_string_lossy();
                        let error = error.to_string();
                        ParsedEscaperError::ParseError(quote_spanned! {span=>
                            compile_error!(concat!("Failed to canonicalize path: `", #path_buf, "`. Original error: ", #error));
                        })
                    },
                    AppendPathError::PrefixNotPresent { prefix, final_path } => {
                        let prefix = prefix.to_string_lossy();
                        let final_path = final_path.to_string_lossy();
                        ParsedEscaperError::ParseError(quote_spanned! {span=>
                            compile_error!(concat!("Template path `", #final_path, "` not within template directory `", #prefix, "`"));
                        })
                    },
                    AppendPathError::NotDirectory(_path_buf) => unreachable!("File is expected, not a directory"),
                    AppendPathError::NotFile(path_buf) => {
                        let path_buf = path_buf.to_string_lossy();
                        ParsedEscaperError::ParseError(quote_spanned! {span=>
                            compile_error!(concat!("Path is not a file: `", #path_buf, "`"));
                        })
                    },
                }
            })
}

/// Error when attempting to append one path onto another one.
enum AppendPathError {
    /// Path does not exist.
    DoesNotExist(PathBuf),
    /// Path is a symlink instead of a file or directory.
    IsSymlink(PathBuf),
    /// Canonicalizing the path failed.
    /// More information in the IO error.
    CanonicalizeError(PathBuf, io::Error),
    /// Final path is outside the directory being appended to.
    /// Absolute paths (`/templates`) or `..` directories can cause this.
    PrefixNotPresent {
        prefix: PathBuf,
        final_path: PathBuf,
    },
    /// Path is not a directory (probably a file).
    NotDirectory(PathBuf),
    /// Path is not a file (probably a directory).
    NotFile(PathBuf),
}

/// Trait to append one path onto another.
trait AppendPath<P: AsRef<Path>> {
    /// Append a path onto an existing path.
    /// Will fail if the new path is outside of the existing path.
    fn append_path(&self, suffix: P, expecting_file: bool) -> Result<Self, AppendPathError>
    where
        Self: Sized;
}
impl<P: AsRef<Path>> AppendPath<P> for PathBuf {
    fn append_path(&self, suffix: P, expecting_file: bool) -> Result<Self, AppendPathError> {
        // Append the suffix to the main path
        let new_path = self.join(suffix);

        // Do some checks before canonicalizing
        // in order to return better error messages.
        if !new_path.starts_with(self) {
            return Err(AppendPathError::PrefixNotPresent {
                prefix: self.clone(),
                final_path: new_path,
            });
        } else if cfg!(feature = "_unreachable") {
            // Skip rest of checks so `canonicalize()` can fail.
        } else if !new_path.exists() {
            return Err(AppendPathError::DoesNotExist(new_path));
        } else if new_path.is_symlink() {
            return Err(AppendPathError::IsSymlink(new_path));
        }

        // Canonicalize to ensure prefix check later is against final path.
        let new_path = new_path
            .canonicalize()
            .map_err(|error| AppendPathError::CanonicalizeError(new_path, error))?;

        // Ensure path is within the original directory
        // and the new path is a file/directory.
        if !new_path.starts_with(self) {
            return Err(AppendPathError::PrefixNotPresent {
                prefix: self.clone(),
                final_path: new_path,
            });
        } else if !expecting_file && !new_path.is_dir() {
            return Err(AppendPathError::NotDirectory(new_path));
        } else if expecting_file && !new_path.is_file() {
            return Err(AppendPathError::NotFile(new_path));
        }

        Ok(new_path)
    }
}

macro_rules! internal_error {
    ($span:expr, $message:expr) => {{
        internal_error!($span, $message, );
    }};
    ($span:expr, $message:expr, $($help:tt)*) => {{
        let message = $message;

        #[cfg(not(feature = "better-internal-errors"))]
        unreachable!(
            "Internal Oxiplate error. Enable `better-internal-errors` feature for an \
             easier-to-debug error message. Error: {}",
            message
        );

        #[cfg(feature = "better-internal-errors")]
        {
            let url = format!(
                "https://github.com/0b10011/oxiplate/issues/new?title={}&labels=internal+error&body={}",
                crate::encode_query_value(&message),
                crate::encode_query_value(
                    r"Error:

```text
PASTE_FULL_ERROR_HERE
```

Template:

```
PASTE_TEMPLATE_HERE
```"
                ),
            );

            ::proc_macro::Diagnostic::spanned(
                $span,
                ::proc_macro::Level::Error,
                format!("Internal Oxiplate error: {}", &message),
            )
            .help(format!("Please open an issue: {url}"))
            $($help)*
            .emit();

            unreachable!("Internal Oxiplate error. See previous error for more information.");
        }
    }};
}

/// Hacky URL query value encoder for internal errors based on:
/// <https://github.com/servo/rust-url/blob/b381851473a5a516f58f2cfc9db300abf7a4eaa7/form_urlencoded/src/lib.rs#L138-L163>
#[cfg(feature = "better-internal-errors")]
fn encode_query_value(input: &str) -> String {
    let mut output = String::with_capacity(input.len());

    for byte in input.as_bytes() {
        match byte {
            b' ' => output.push('+'),
            b'*' | b'-' | b'.' | b'0'..=b'9' | b'A'..=b'Z' | b'_' | b'a'..=b'z' => output.push_str(
                ::std::str::from_utf8(&[*byte]).expect("Error messages should always be UTF8-safe"),
            ),
            _ => output.push_str(percent_encode_byte(*byte)),
        }
    }

    output
}

/// Return the percent-encoding of the given byte taken from:
/// <https://github.com/servo/rust-url/blob/a66f4220895c3cc84ae623c218466710eb3a812f/percent_encoding/src/lib.rs#L60-L97>
#[inline]
#[cfg(feature = "better-internal-errors")]
fn percent_encode_byte(byte: u8) -> &'static str {
    use std::str::from_utf8;

    static ENC_TABLE: &[u8; 768] = b"\
        %00%01%02%03%04%05%06%07%08%09%0A%0B%0C%0D%0E%0F\
        %10%11%12%13%14%15%16%17%18%19%1A%1B%1C%1D%1E%1F\
        %20%21%22%23%24%25%26%27%28%29%2A%2B%2C%2D%2E%2F\
        %30%31%32%33%34%35%36%37%38%39%3A%3B%3C%3D%3E%3F\
        %40%41%42%43%44%45%46%47%48%49%4A%4B%4C%4D%4E%4F\
        %50%51%52%53%54%55%56%57%58%59%5A%5B%5C%5D%5E%5F\
        %60%61%62%63%64%65%66%67%68%69%6A%6B%6C%6D%6E%6F\
        %70%71%72%73%74%75%76%77%78%79%7A%7B%7C%7D%7E%7F\
        %80%81%82%83%84%85%86%87%88%89%8A%8B%8C%8D%8E%8F\
        %90%91%92%93%94%95%96%97%98%99%9A%9B%9C%9D%9E%9F\
        %A0%A1%A2%A3%A4%A5%A6%A7%A8%A9%AA%AB%AC%AD%AE%AF\
        %B0%B1%B2%B3%B4%B5%B6%B7%B8%B9%BA%BB%BC%BD%BE%BF\
        %C0%C1%C2%C3%C4%C5%C6%C7%C8%C9%CA%CB%CC%CD%CE%CF\
        %D0%D1%D2%D3%D4%D5%D6%D7%D8%D9%DA%DB%DC%DD%DE%DF\
        %E0%E1%E2%E3%E4%E5%E6%E7%E8%E9%EA%EB%EC%ED%EE%EF\
        %F0%F1%F2%F3%F4%F5%F6%F7%F8%F9%FA%FB%FC%FD%FE%FF\
        ";

    let index = usize::from(byte) * 3;
    // ENC_TABLE is ascii-only,
    // so any subset of it should be ascii-only too,
    // which is valid utf8.
    // But since this is for ideally non-existent internal errors,
    // calling `from_utf8()` instead of `from_utf8_unchecked()`
    // is a very acceptable performance penalty
    // to avoid using `unsafe`.
    from_utf8(&ENC_TABLE[index..index + 3]).expect("String should always be valid UTF-8")
}

pub(crate) use internal_error;
