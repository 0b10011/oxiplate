use std::marker::PhantomData;

use proc_macro2::Literal;

use super::LiteralExpression;
use crate::parser::Never;
use crate::template::parser::expression::Expression;
use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct Char<'a> {
    value: char,
    source: &'a Source<'a>,
}

impl<'a> Char<'a> {
    /// Helper function to build a char for a test.
    #[cfg(test)]
    pub(crate) fn new_for_test(value: char, source: &'a Source<'a>) -> Self {
        Self { value, source }
    }

    /// Parse char literal (e.g., `'a'`).
    /// See: <https://doc.rust-lang.org/reference/tokens.html#character-literals>
    pub(in crate::template::parser) fn parser() -> CharParser<'a> {
        CharParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> &Source<'a> {
        self.source
    }
}

impl<'a> ToTokensWithState<'a> for Char<'a> {
    fn to_tokens_with_state(&self, _state: &State<'a>) -> BuiltTokens {
        let mut literal = Literal::character(self.value);
        literal.set_span(self.source.span_token());
        (quote! { #literal }, EstimatedLength::new(1))
    }
}

impl<'a> From<Char<'a>> for Expression<'a> {
    fn from(value: Char<'a>) -> Self {
        Expression::Char(value)
    }
}

impl<'a> From<Char<'a>> for LiteralExpression<'a> {
    fn from(value: Char<'a>) -> Self {
        Self::Char(value)
    }
}

/// Parse char literal (e.g., `'a'`).
/// See: <https://doc.rust-lang.org/reference/tokens.html#character-literals>
pub(in crate::template::parser) struct CharParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for CharParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Char<'a>;

    /// Parse char literal (e.g., `'a'`).
    /// See: <https://doc.rust-lang.org/reference/tokens.html#character-literals>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, token) = tokens.take()?;

        let TokenKind::Char(char) = token.kind() else {
            return Err(Error::Recoverable {
                message: "Not `Char` token kind".to_string(),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        };

        Ok((
            tokens,
            Char {
                value: *char,
                source: token.source(),
            },
        ))
    }

    #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
            as Never<Self::TokenKind, Self::IntermediateOutput>
    }

    #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
    fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        unimplemented!("Parsing is fully handled by `Self::parse()`");
    }
}
