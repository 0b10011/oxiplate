use std::fmt::Debug;

use proc_macro2::{Ident, Span};
use syn::Path;
use syn::spanned::Spanned;

use super::Item;
use super::expression::{Expression, Identifier, expression};
use super::item::tag_end;
use crate::config::EscaperGroup;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::{TagKind, Token};

pub(in crate::template::parser) enum EscaperType<'a: 'b, 'b> {
    Default,
    Specified((String, &'b EscaperGroup), Span, &'b Identifier<'a>),
    Raw,
}

macro_rules! token_error {
    ($span:ident, $message:literal $(,)?) => {
        (
            quote_spanned! {$span=> compile_error!($message); },
            EstimatedLength::new(0),
        )
    };
}

/// Expression to output and the specified escaper.
/// If no escaper is provided,
/// the _default_ escaper is assumed.
#[derive(Debug)]
pub(crate) struct Writ<'a> {
    escaper: Option<Escaper<'a>>,
    expression: Expression<'a>,
    source: Source<'a>,
}

impl<'a> Writ<'a> {
    pub(crate) fn source(&self) -> &Source<'a> {
        &self.source
    }

    pub(in crate::template::parser) fn escaper_type<'b>(
        escaper: Option<&'b Escaper<'a>>,
        state: &'b State<'a>,
    ) -> Result<EscaperType<'a, 'b>, BuiltTokens> {
        match escaper {
            Some(Escaper {
                group: Some(group),
                escaper,
            }) => {
                if let Some(escaper_group) = state.config.escaper_groups.get(group.as_str()) {
                    Ok(EscaperType::Specified(
                        (group.as_str().to_owned(), escaper_group),
                        group.source().span_token(),
                        escaper,
                    ))
                } else {
                    let span = group.source().span_token();
                    Err((
                        quote_spanned! {span=>
                            compile_error!("Invalid escaper group specified");
                        },
                        EstimatedLength::new(0),
                    ))
                }
            }
            Some(Escaper {
                group: None,
                escaper,
            }) => {
                #[cfg(feature = "_unreachable")]
                if escaper.as_str() == "default" {
                    return Ok(EscaperType::Default);
                }

                if escaper.as_str() == "raw" {
                    Ok(EscaperType::Raw)
                } else if let Some((name, group)) = &state.default_escaper_group {
                    Ok(EscaperType::Specified(
                        (name.clone(), group),
                        escaper.source().span_token(),
                        escaper,
                    ))
                } else if state.failed_to_set_default_escaper_group {
                    Err((
                        quote! { compile_error!("Some writ tokens were not generated due to an error setting the default escaper group."); },
                        EstimatedLength::new(0),
                    ))
                } else if let Some((name, group)) = &state.inferred_escaper_group {
                    Ok(EscaperType::Specified(
                        (name.clone(), group),
                        escaper.source().span_token(),
                        escaper,
                    ))
                } else if let Some(fallback_group) = &state.config.fallback_escaper_group {
                    if let Some(escaper_group) =
                        state.config.escaper_groups.get(fallback_group.as_str())
                    {
                        Ok(EscaperType::Specified(
                            (fallback_group.to_owned(), escaper_group),
                            escaper.source().span_token(),
                            escaper,
                        ))
                    } else {
                        // This should have been caught during initial parsing of the config,
                        // but leaving a helpful error message just in case.
                        let span = escaper.source().span_token();
                        let fallback_group = fallback_group.as_str();
                        Err((
                            quote_spanned! {span=>
                                compile_error!(concat!("Escaper could not be found because an invalid fallback escaper group `", #fallback_group, "` was specified in `/oxiplate.toml`. Specify the escaper group in the writ, or fix the fallback escaper group in `/oxiplate.toml`."));
                            },
                            EstimatedLength::new(0),
                        ))
                    }
                } else {
                    let span = escaper.source().span_token();

                    #[cfg(not(feature = "config"))]
                    return Err((
                        quote_spanned! {span=>
                            compile_error!(
                                r#"An escaper other than "raw" is specified, but the `config` feature is turned off, so no escaper groups are defined that might otherwise match."#
                            );
                        },
                        EstimatedLength::new(0),
                    ));

                    #[cfg(all(feature = "config", feature = "built-in-escapers"))]
                    return Err((
                        quote_spanned! {span=>
                            compile_error!(
                                r#"No escaper group was selected and the specified escaper is not "raw". Consider setting a value for `fallback_escaper_group` in `/oxiplate.toml`."#
                            );
                        },
                        EstimatedLength::new(0),
                    ));

                    #[cfg(all(feature = "config", not(feature = "built-in-escapers")))]
                    return Err((
                        quote_spanned! {span=>
                            compile_error!(
                                r#"No fallback escaper group defined and the specified escaper is not "raw". Consider setting a value for `fallback_escaper_group` in `/oxiplate.toml`, or turn on the `built-in-escapers` Oxiplate feature."#,
                            );
                        },
                        EstimatedLength::new(0),
                    ));
                }
            }
            None => Ok(EscaperType::Default),
        }
    }

    pub(in crate::template::parser) fn escaper_default(
        state: &State,
        span: Span,
        text: &TokenStream,
        estimated_length: EstimatedLength,
    ) -> BuiltTokens {
        if state.config.require_specifying_escaper {
            return token_error!(
                span,
                r"Escapers must be specified on all writs due to `require_specifying_escaper` config setting being set to `true` in `/oxiplate.toml`."
            );
        } else if state.failed_to_set_default_escaper_group {
            return (
                quote! { compile_error!("Some writ tokens were not generated due to an error setting the default escaper group."); },
                EstimatedLength::new(0),
            );
        }

        let default_group: &(String, EscaperGroup) = if let Some(default_group) =
            &state.default_escaper_group
        {
            default_group
        } else if let Some(inferred_group) = &state.inferred_escaper_group {
            inferred_group
        } else if let Some(fallback_group_name) = &state.config.fallback_escaper_group {
            if fallback_group_name == "raw" {
                #[cfg(not(feature = "_oxiplate"))]
                return (
                    quote_spanned! {span=> oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(#text)))?; },
                    estimated_length,
                );

                #[cfg(feature = "_oxiplate")]
                return (
                    quote_spanned! {span=>
                        (&&::oxiplate::private::UnescapedTextWrapper::new(
                            ::oxiplate::PreparedText::AlreadyEscaped(&(#text))
                        ))
                        .oxiplate_write_raw(oxiplate_formatter)?
                    },
                    estimated_length,
                );
            }

            let Some(fallback_group) = state.config.escaper_groups.get(fallback_group_name) else {
                // This should have been caught during initial parsing of the config,
                // but leaving a helpful error message just in case.
                return token_error!(
                    span,
                    "Invalid fallback escaper group specified. Make sure the escaper name in the \
                     template matches the name set in `/oxiplate.toml`.",
                );
            };

            &(fallback_group_name.clone(), fallback_group.clone())
        } else {
            #[cfg(not(feature = "config"))]
            return token_error!(
                span,
                r#"No escaper is specified, it could not be inferred from the template's file extension, and the "config" feature is turned off so no default escaper group could be defined. Check to make sure the template's file extension is correct."#,
            );

            #[cfg(feature = "config")]
            return token_error!(
                span,
                r#"No escaper is specified, it could not be inferred from the template's file extension, and there was also no fallback escaper group defined. Check to make sure the template's file extension is correct. If escaping is not wanted in ANY files, set `fallback_escaper_group = "raw"` in `/oxiplate.toml`. If escaping is not wanted just in this one instance, prefix the writ with `raw:`."#,
            );
        };

        let Ok(group) = syn::LitStr::new(&default_group.1.escaper, span).parse::<Path>() else {
            return token_error!(
                span,
                r#"Unparseable default escaper group path. Make sure the escaper path is correct in \
                            `/oxiplate.toml`. It should look something like `escaper = "::oxiplate::escapers::html::HtmlEscaper"`."#,
            );
        };

        if cfg!(not(feature = "_oxiplate")) {
            let default_group = &default_group.0;
            (
                quote_spanned! {span=>
                    compile_error!(concat!(
                        "Attempting to escape using the default escaper within the group `",
                        #default_group,
                        "`, but escaping is only available when using `oxiplate`; not when using `oxiplate-derive` directly. Consider using `oxiplate` instead or setting `fallback_escaper_group` to `raw` in `/oxiplate.toml` to turn off escaping.",
                    ))
                },
                EstimatedLength::new(0),
            )
        } else {
            (
                quote_spanned! {span=>
                    (&&::oxiplate::private::UnescapedTextWrapper::new(
                        (&&#group::build_text_handler(&(#text)))
                            .prepare_text_for_output(&<#group as ::oxiplate::Escaper>::DEFAULT),
                    ))
                    .oxiplate_write_escaped(
                        oxiplate_formatter,
                        &<#group as ::oxiplate::Escaper>::DEFAULT,
                    )?
                },
                estimated_length,
            )
        }
    }

    pub(in crate::template::parser) fn escaper_specified(
        state: &State,
        group: &(String, &EscaperGroup),
        group_span: Span,
        escaper: &Identifier,
        span: Span,
        text: &TokenStream,
        estimated_length: EstimatedLength,
    ) -> BuiltTokens {
        if state.failed_to_set_default_escaper_group {
            return (
                quote! { compile_error!("Some writ tokens were not generated due to an error setting the default escaper group."); },
                EstimatedLength::new(0),
            );
        }

        let escaper = Ident::new(escaper.as_str(), escaper.source().span_token());
        if let Ok(group) = syn::LitStr::new(&group.1.escaper, group_span).parse::<Path>() {
            let escaper_path = quote_spanned! {group_span=> #group :: #escaper };

            // FIXME: What if `oxiplate_derive` is being used?
            return (
                quote_spanned! {span=>
                    (&&::oxiplate::private::UnescapedTextWrapper::new(
                        (&&#group::build_text_handler(&(#text)))
                            .prepare_text_for_output(&#escaper_path),
                    ))
                    .oxiplate_write_escaped(
                        oxiplate_formatter,
                        &#escaper_path,
                    )?
                },
                estimated_length,
            );
        }

        token_error!(span, r"Failed to build escape function call")
    }

    pub(in crate::template::parser) fn escaper_raw(
        text: &TokenStream,
        estimated_length: EstimatedLength,
    ) -> BuiltTokens {
        let span = text.span();

        #[cfg(not(feature = "_oxiplate"))]
        return (
            quote_spanned! {span=>
                oxiplate_formatter.write_str(&alloc::string::ToString::to_string(&(#text)))?;
            },
            estimated_length,
        );

        #[cfg(feature = "_oxiplate")]
        return (
            quote_spanned! {span=>
                (&&::oxiplate::private::UnescapedTextWrapper::new(
                    ::oxiplate::PreparedText::AlreadyEscaped(&(#text))
                ))
                .oxiplate_write_raw(oxiplate_formatter)?
            },
            estimated_length,
        );
    }
}

impl<'a> ToTokensWithState<'a> for Writ<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut estimated_length = EstimatedLength::new(0);

        let (text, text_length) = self.expression.to_tokens_with_state(state);
        estimated_length += text_length;

        let span = self.source.span_token();

        if !state.should_output() {
            return (
                quote_spanned! {span=>
                    let _ = #text;
                },
                EstimatedLength::new(0),
            );
        }

        let escaper_type: EscaperType = match Self::escaper_type(self.escaper.as_ref(), state) {
            Ok(escaper_type) => escaper_type,
            Err(tokens) => return tokens,
        };

        match escaper_type {
            EscaperType::Default => {
                if state.in_filter_block {
                    Self::escaper_raw(&text, estimated_length)
                } else {
                    Self::escaper_default(state, span, &text, estimated_length)
                }
            }
            EscaperType::Specified(group, group_span, escaper) => {
                if state.in_filter_block {
                    return (
                        quote_spanned! {span=>
                            compile_error!(
                                "Escaper is not allowed to be specified on a writ inside of a filter block because the filter block decides the final escaping that will occur on the contents of the entire block. Remove the specified escaper or move the writ outside of the filter block."
                            );
                        },
                        EstimatedLength::new(0),
                    );
                }

                Self::escaper_specified(
                    state,
                    &group,
                    group_span,
                    escaper,
                    span,
                    &text,
                    estimated_length,
                )
            }
            EscaperType::Raw => {
                if state.in_filter_block {
                    return (
                        quote_spanned! {span=>
                            compile_error!(
                                "`raw` is not allowed to be specified on a writ inside of a filter block because the filter block decides the final escaping that will occur on the contents of the entire block. Remove `raw:` or move the writ outside of the filter block."
                            );
                        },
                        EstimatedLength::new(0),
                    );
                }
                Self::escaper_raw(&text, estimated_length)
            }
        }
    }
}

impl<'a> From<Writ<'a>> for Item<'a> {
    fn from(writ: Writ<'a>) -> Self {
        Item::Writ(writ)
    }
}

#[derive(Debug)]
pub(in crate::template::parser) struct Escaper<'a> {
    group: Option<Identifier<'a>>,
    escaper: Identifier<'a>,
}

impl<'a> Escaper<'a> {
    pub(in crate::template::parser) fn new(
        group: Option<Identifier<'a>>,
        escaper: Identifier<'a>,
    ) -> Self {
        Self { group, escaper }
    }
}

pub(in crate::template::parser) fn writ(open_tag_source: Source) -> WritParser {
    WritParser { open_tag_source }
}
pub(in crate::template::parser) struct WritParser<'a> {
    open_tag_source: Source<'a>,
}

impl<'a> Parser<'a> for WritParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        Option<(
            Option<(Identifier<'a>, &'a Token<'a>)>,
            Identifier<'a>,
            &'a Token<'a>,
        )>,
        Expression<'a>,
        (Option<Item<'a>>, Source<'a>),
    );
    type Output = (Item<'a>, Option<Item<'a>>);

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            ignore_recoverable_errors((
                ignore_recoverable_errors((Identifier::parser(), take(TokenKind::Period))),
                Identifier::parser(),
                take(TokenKind::Colon),
            )),
            cut("Expected an expression in the writ", expression(true)),
            tag_end(TagKind::Writ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (escaper_info, output, (trailing_whitespace, end_tag)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let escaper_source = escaper_info.as_ref().map(|escaper_info| {
            if let Some((escaper_group, dot)) = &escaper_info.0 {
                escaper_group
                    .source()
                    .clone()
                    .merge(dot.source(), "Dot expected after escaper group")
                    .merge(escaper_info.1.source(), "Escaper name expected after group")
            } else {
                escaper_info.1.source().clone()
            }
            .merge(escaper_info.2.source(), "Colon expected after escaper name")
        });

        #[cfg_attr(not(feature = "_oxiplate"), allow(unused_variables))]
        let escaper = escaper_info.map(|(escaper_group, escaper, _colon)| Escaper {
            group: escaper_group.map(|(escaper_group, _dot)| escaper_group),
            escaper,
        });

        let source = self
            .open_tag_source
            .clone()
            .merge_some(escaper_source.as_ref(), "Escaper expected after whitespace")
            .merge(&output.source(), "Expression expected after escaper")
            .merge(&end_tag, "End tag expected after whitespace");

        Ok((
            Writ {
                escaper,
                expression: output,
                source,
            }
            .into(),
            trailing_whitespace,
        ))
    }
}
