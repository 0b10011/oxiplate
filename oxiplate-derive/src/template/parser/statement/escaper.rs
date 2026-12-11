use proc_macro2::Literal;

use super::{Statement, StatementKind};
use crate::template::parser::expression::{Identifier, Keyword, KeywordParser};
use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct DefaultEscaper<'a> {
    pub(crate) tag: Keyword<'a>,
    pub(crate) escaper: Identifier<'a>,
    pub(crate) can_replace_inferred_escaper: bool,
}

impl<'a> From<DefaultEscaper<'a>> for StatementKind<'a> {
    fn from(statement: DefaultEscaper<'a>) -> Self {
        StatementKind::DefaultEscaper(statement)
    }
}

impl<'a> ToTokensWithMutState<'a> for DefaultEscaper<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        if cfg!(not(feature = "_oxiplate")) {
            let span = self.tag.source().span_token();
            return (
                quote_spanned! {span=>
                    compile_error!(
                        "The default escaper group can only be set when using `oxiplate`; `oxiplate-derive` does not support escaping on its own."
                    );
                },
                EstimatedLength::new(0),
            );
        } else if state.default_escaper_group.is_some() {
            state.failed_to_set_default_escaper_group = true;

            let span = self.tag.source().span_token();
            let tag = self.tag.source().as_str();
            let tag_span = self.tag.source().span_token();
            let tag = quote_spanned! {tag_span=> #tag };

            return (
                quote_spanned! {span=> compile_error!(concat!("Unexpected '", #tag, "' statement after already setting the default escaper group")); },
                EstimatedLength::new(0),
            );
        } else if state.has_content {
            state.failed_to_set_default_escaper_group = true;

            let span = self.tag.source().span_token();
            let tag = self.tag.source().as_str();
            let tag_span = self.tag.source().span_token();
            let tag = quote_spanned! {tag_span=> #tag };

            return (
                quote_spanned! {span=> compile_error!(concat!("Unexpected '", #tag, "' statement after content already present in template")); },
                EstimatedLength::new(0),
            );
        }
        if !self.can_replace_inferred_escaper {
            if let Some(inferred_escaper_group) = &state.inferred_escaper_group {
                if inferred_escaper_group.0 != self.escaper.as_str() {
                    state.failed_to_set_default_escaper_group = true;

                    let mut default_escaper = Literal::string(self.escaper.as_str());
                    default_escaper.set_span(self.escaper.source().span_token());
                    let inferred_escaper_group = &inferred_escaper_group.0;
                    let span = self.escaper.source().span_token();

                    return (
                        quote_spanned! {span=>
                            compile_error!(concat!(
                                "Setting the default escaper group to `",
                                #default_escaper,
                                "` failed due to the inferred escaper group already being set to `",
                                #inferred_escaper_group,
                                "`. If this was intentional, consider using `replace_escaper_group` instead."
                            ));
                        },
                        EstimatedLength::new(0),
                    );
                }
            }
        }

        if let Some(default_escaper_group) = state.config.escaper_groups.get(self.escaper.as_str())
        {
            state.default_escaper_group = Some((
                self.escaper.as_str().to_owned(),
                default_escaper_group.clone(),
            ));
        } else {
            state.failed_to_set_default_escaper_group = true;

            let span = self.escaper.source().span_token();
            let mut default_escaper = Literal::string(self.escaper.as_str());
            default_escaper.set_span(span);
            let mut available_escaper_groups = state
                .config
                .escaper_groups
                .keys()
                .map(|key| &**key)
                .collect::<Vec<&str>>();
            available_escaper_groups.sort_unstable();
            let mut available_escaper_groups =
                Literal::string(&available_escaper_groups.join(", "));
            available_escaper_groups.set_span(span);

            return (
                quote_spanned! {span=>
                   compile_error!(concat!(
                       "No escaper group named `",
                       #default_escaper,
                       "` was found. Available: ",
                       #available_escaper_groups,
                   ));
                },
                EstimatedLength::new(0),
            );
        }

        (TokenStream::new(), EstimatedLength::new(0))
    }
}

pub(in crate::template::parser) fn parse_default_escaper_group<'a>() -> DefaultEscaperGroupParser<'a>
{
    DefaultEscaperGroupParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct DefaultEscaperGroupParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for DefaultEscaperGroupParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Identifier<'a>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            alt((
                KeywordParser::new("default_escaper_group"),
                KeywordParser::new("replace_escaper_group"),
                #[cfg(feature = "_unreachable")]
                KeywordParser::new("unreachable_escaper_group"),
            )),
            cut("Expected an escaper group name", Identifier::parser()),
        )
    }

    #[inline]
    fn convert(&self, (tag, escaper): Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let can_replace_inferred_escaper = match tag.source().as_str() {
            "default_escaper_group" => false,
            "replace_escaper_group" => true,
            _ => internal_error!(
                tag.source().span_token().unwrap(),
                "Unhandled default escaper group tag"
            ),
        };

        let source = tag
            .source()
            .clone()
            .merge(escaper.source(), "Escaper name expected after whitespace");

        Ok(Statement {
            kind: DefaultEscaper {
                tag,
                escaper,
                can_replace_inferred_escaper,
            }
            .into(),
            source,
        })
    }
}
