use super::{Expression, expression};
use crate::template::parser::prelude::*;

/// A parenthesized group.
/// E.g., `(a + b)`.
#[derive(Debug)]
pub(crate) struct Group<'a> {
    /// Expression contained by the parentheses.
    expression: Box<Expression<'a>>,

    /// Source for the entire group, including the parentheses.
    source: Source<'a>,
}

impl<'a> Group<'a> {
    /// Parse a parenthesized group.
    pub(in crate::template::parser) fn parser() -> GroupParser<'a> {
        GroupParser {
            phantom_data: PhantomData,
        }
    }

    /// Source for the entire group, including the parentheses.
    pub fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for Group<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let (expression, expression_length) = self.expression.to_tokens_with_state(state);
        let span = self.source().span_token();
        (quote_spanned! {span=> ( #expression ) }, expression_length)
    }
}

impl<'a> From<Group<'a>> for Expression<'a> {
    fn from(value: Group<'a>) -> Self {
        Expression::Group(value)
    }
}

/// Parse a parenthesized group.
pub(in crate::template::parser) struct GroupParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for GroupParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = Group<'a>;

    /// Parse a parenthesized group.
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, (open, expression, close)) = (
            take(TokenKind::OpenParenthese),
            context("Expected an expression after `(`", expression(true)),
            context(
                "Expected `)` after expression",
                take(TokenKind::CloseParenthese),
            ),
        )
            .parse(tokens)?;

        let source = expression
            .source()
            .merge(close.source(), "`)` expected after expression");

        Ok((
            tokens,
            Group {
                expression: Box::new(expression),
                source: open
                    .source()
                    .clone()
                    .merge(&source, "Expression and `)` expected after `(`"),
            },
        ))
    }
}
