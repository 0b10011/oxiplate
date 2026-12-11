use proc_macro2::Ident;

use super::LiteralExpression;
use crate::parser::Never;
use crate::template::parser::expression::Expression;
use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct Bool<'a> {
    value: bool,
    source: &'a Source<'a>,
}

impl<'a> Bool<'a> {
    /// Parses a bool value: `true` or `false`.
    /// See: <https://doc.rust-lang.org/reference/types/boolean.html>
    pub(in crate::template::parser) fn parser() -> BoolParser<'a> {
        BoolParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> &Source<'a> {
        self.source
    }
}

impl<'a> ToTokensWithState<'a> for Bool<'a> {
    fn to_tokens_with_state(&self, _state: &State<'a>) -> BuiltTokens {
        let ident = if self.value { "true" } else { "false" };
        let literal = Ident::new(ident, self.source.span_token());
        (quote! { #literal }, EstimatedLength::new(0))
    }
}

impl<'a> From<Bool<'a>> for Expression<'a> {
    fn from(value: Bool<'a>) -> Self {
        Expression::Bool(value)
    }
}

impl<'a> From<Bool<'a>> for LiteralExpression<'a> {
    fn from(value: Bool<'a>) -> Self {
        Self::Bool(value)
    }
}

/// Parses a bool value: `true` or `false`.
/// See: <https://doc.rust-lang.org/reference/types/boolean.html>
pub(in crate::template::parser) struct BoolParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for BoolParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Bool<'a>;

    /// Parses a bool value: `true` or `false`.
    /// See: <https://doc.rust-lang.org/reference/types/boolean.html>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, token) = tokens.take()?;

        let TokenKind::Bool(value) = token.kind() else {
            return Err(Error::Recoverable {
                message: "Not `Bool` token kind".to_string(),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        };

        Ok((
            tokens,
            Bool {
                value: *value,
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
