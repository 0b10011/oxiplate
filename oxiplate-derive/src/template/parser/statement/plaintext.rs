use std::mem;

use super::{Statement, StatementKind};
use crate::template::parser::expression::{Keyword, KeywordParser};
use crate::template::parser::item::Item;
use crate::template::parser::prelude::*;
use crate::template::parser::r#static::Static;
use crate::template::parser::template::Template;

#[derive(Debug)]
pub(in crate::template::parser) struct PlainText<'a> {
    leading_whitespace: Option<Static<'a>>,
    text: Option<Source<'a>>,
    trailing_whitespace: Option<Static<'a>>,
    errors: Template<'a>,
    is_ended: bool,
}

impl<'a> PlainText<'a> {
    /// Build a new `PlainText` item for a test.
    #[cfg(test)]
    pub(in crate::template::parser) fn new_for_test() -> Self {
        Self {
            leading_whitespace: None,
            text: None,
            trailing_whitespace: None,
            errors: Template(Vec::new()),
            is_ended: false,
        }
    }

    pub(in crate::template::parser) fn parser() -> PlainTextParser<'a> {
        PlainTextParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn end_parser() -> PlainTextEndParser<'a> {
        PlainTextEndParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn add_item(&mut self, item: Item<'a>) {
        if self.is_ended {
            internal_error!(
                item.source().span_token().unwrap(),
                "Attempted to add item to ended `plaintext` statement",
            );
        }

        match item {
            Item::Statement(Statement {
                kind: StatementKind::EndPlainText,
                ..
            }) => self.is_ended = true,
            Item::CompileError { .. } => self.errors.0.push(item),
            Item::Whitespace(whitespace) => {
                if self.text.is_none() {
                    self.leading_whitespace = Some(whitespace);
                } else {
                    self.trailing_whitespace = Some(whitespace);
                }
            }
            _ => {
                if self.trailing_whitespace.is_some() {
                    let trailing_whitespace = mem::take(&mut self.trailing_whitespace)
                        .expect("Just checked if trailing whitespace was `Some()`");
                    self.text = Some(
                        trailing_whitespace
                            .1
                            .append_to_some(self.text.clone(), "Whitespace expected after text"),
                    );
                }

                self.text = Some(item.source().append_to_some(
                    self.text.clone(),
                    "Text expected after previous whitespace or text",
                ));
            }
        }
    }

    pub(in crate::template::parser) fn is_ended(&self) -> bool {
        self.is_ended
    }
}

impl<'a> From<PlainText<'a>> for StatementKind<'a> {
    fn from(statement: PlainText<'a>) -> Self {
        StatementKind::PlainText(statement)
    }
}

impl<'a> ToTokensWithMutState<'a> for PlainText<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let mut estimated_length = EstimatedLength::new(0);
        let mut to_write = Vec::with_capacity(3);
        let mut source = None;

        // Append leading whitespace that may have been adjusted by the tag.
        if let Some(ref leading_whitespace) = self.leading_whitespace {
            if !leading_whitespace.0.is_empty() {
                source = Some(leading_whitespace.1.clone());
                let leading_whitespace = leading_whitespace.0;
                estimated_length += EstimatedLength::new(leading_whitespace.len());
                to_write.push(quote! { #leading_whitespace });
            }
        }

        // Append text.
        if let Some(ref text_source) = self.text {
            let text = text_source.as_str();
            source =
                Some(text_source.append_to_some(source, "Text expected after leading whitespace"));
            estimated_length += EstimatedLength::new(text.len());
            to_write.push(quote! { #text });
        }

        // Append trailing whitespace that may have been adjusted by the tag.
        if let Some(ref trailing_whitespace) = self.trailing_whitespace {
            if !trailing_whitespace.0.is_empty() {
                source = Some(
                    trailing_whitespace
                        .1
                        .append_to_some(source, "Trailing whitespace expected after text"),
                );
                let trailing_whitespace = trailing_whitespace.0;
                estimated_length += EstimatedLength::new(trailing_whitespace.len());
                to_write.push(quote! { #trailing_whitespace });
            }
        }

        // Build tokens for outputting text.
        let mut tokens = if let Some(source) = source {
            let span = source.span_token();

            quote_spanned! {span=>
                oxiplate_formatter.write_str( concat!( #(#to_write),* ) )?;
            }
        } else {
            quote! {}
        };

        // Append any errors.
        if !self.errors.0.is_empty() {
            let (errors, _) = self.errors.to_tokens_with_mut_state(state);
            tokens.append_all(errors);
        }

        (tokens, estimated_length)
    }
}

pub(in crate::template::parser) struct PlainTextParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PlainTextParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("plaintext")
    }

    #[inline]
    fn convert(
        &self,
        plaintext_keyword: Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = plaintext_keyword.source().to_owned();

        Ok(Statement {
            kind: PlainText {
                leading_whitespace: None,
                text: None,
                trailing_whitespace: None,
                errors: Template(Vec::new()),
                is_ended: false,
            }
            .into(),
            source,
        })
    }
}

pub(in crate::template::parser) struct PlainTextEndParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PlainTextEndParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("endplaintext")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::EndPlainText,
            source: output.source().clone(),
        })
    }
}
