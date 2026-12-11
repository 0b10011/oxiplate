use proc_macro2::Literal;

use super::{Expression, NestedExpression};
use crate::template::parser::prelude::*;

/// Tuple index expression (`expr.tuple_index`).
///
/// See:
/// - <https://doc.rust-lang.org/reference/expressions/tuple-expr.html#railroad-TupleIndexingExpression>
#[derive(Debug)]
pub(crate) struct TupleIndexingExpression<'a> {
    /// Expression being indexed into.
    pub(super) expression: Box<Expression<'a>>,

    period: Source<'a>,
    index: TupleIndex<'a>,
}

impl<'a> TupleIndexingExpression<'a> {
    /// Parses a tuple index expression (`expr.tuple_index`).
    ///
    /// See:
    /// - <https://doc.rust-lang.org/reference/expressions/tuple-expr.html#railroad-TupleIndexingExpression>
    pub(in crate::template::parser) fn parser() -> TupleIndexingExpressionParser<'a> {
        TupleIndexingExpressionParser {
            phantom_data: PhantomData,
        }
    }

    /// Builds source for entire expression.
    pub fn source(&self) -> Source<'a> {
        self.expression
            .source()
            .merge(&self.period, "`.` should follow expression")
            .merge(self.index.source(), "Index should follow `.`")
    }
}

impl<'a> ToTokensWithState<'a> for TupleIndexingExpression<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let span = self.period.span_token();
        let (expression, estimated_length) = self.expression.to_tokens_with_state(state);
        let (index, _index_length) = self.index.to_tokens_with_state(state);
        (
            quote_spanned! {span=> #expression . #index },
            estimated_length,
        )
    }
}

/// Parses a tuple index expression (`expr.tuple_index`).
///
/// See:
/// - <https://doc.rust-lang.org/reference/expressions/tuple-expr.html#railroad-TupleIndexingExpression>
pub(in crate::template::parser) struct TupleIndexingExpressionParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TupleIndexingExpressionParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = Box<NestedExpression<'a>>;

    /// Parses a tuple index expression (`expr.tuple_index`).
    ///
    /// See:
    /// - <https://doc.rust-lang.org/reference/expressions/tuple-expr.html#railroad-TupleIndexingExpression>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, (period, index)) =
            (into(take(TokenKind::Period)), TupleIndex::parser()).parse(tokens)?;

        Ok((
            tokens,
            Box::new(|expression: Expression<'a>| {
                Expression::TupleIndex(TupleIndexingExpression {
                    expression: Box::new(expression),
                    period,
                    index,
                })
            }),
        ))
    }
}

/// Tuple index.
///
/// See:
/// - <https://doc.rust-lang.org/reference/tokens.html#grammar-TUPLE_INDEX>
#[derive(Debug)]
pub(crate) struct TupleIndex<'a> {
    index: Source<'a>,
    literal: Literal,
}

impl<'a> TupleIndex<'a> {
    /// Parses a tuple index.
    ///
    /// See:
    /// - <https://doc.rust-lang.org/reference/tokens.html#grammar-TUPLE_INDEX>
    pub(in crate::template::parser) fn parser() -> TupleIndexParser<'a> {
        TupleIndexParser {
            phantom_data: PhantomData,
        }
    }

    /// Builds source for entire expression.
    pub fn source(&self) -> &Source<'a> {
        &self.index
    }
}

impl<'a> ToTokensWithState<'a> for TupleIndex<'a> {
    fn to_tokens_with_state(&self, _state: &State<'a>) -> BuiltTokens {
        (self.literal.to_token_stream(), EstimatedLength::new(0))
    }
}

pub(in crate::template::parser) struct TupleIndexParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TupleIndexParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = TupleIndex<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, index): (_, Source) = (alt((
            into(take(TokenKind::DecLiteral)),
            into(take(TokenKind::BinLiteral)),
            into(take(TokenKind::OctLiteral)),
            into(take(TokenKind::HexLiteral)),
        )))
        .parse(tokens)?;

        let mut literal = match index.as_str().parse::<Literal>() {
            Ok(literal) => literal,
            Err(error) => {
                #[cfg(not(feature = "better-internal-errors"))]
                let _ = error;

                internal_error!(
                    index.span_token().unwrap(),
                    "Failed to parse tuple index as a literal",
                    .span_help(error.span().unwrap(), format!("Original error: {error}")
                ));
            }
        };
        literal.set_span(index.span_token());

        Ok((tokens, TupleIndex { index, literal }))
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::tokenizer::Token;
    use crate::tokenizer::Eof;

    #[test]
    #[should_panic = "internal error: entered unreachable code: Internal Oxiplate error. Enable \
                      `better-internal-errors` feature for an easier-to-debug error message. \
                      Error: Failed to parse tuple index as a literal"]
    fn malformed_index() {
        test_source!(source = "19 89");

        TupleIndex::parser()
            .parse(TokenSlice::new(
                &[Ok(Token::new(TokenKind::DecLiteral, &source, None))],
                &Eof::for_test(source),
            ))
            .unwrap();
    }
}
