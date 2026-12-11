use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct PrefixOperator<'a> {
    source: &'a Source<'a>,
    kind: PrefixOperatorKind,
}

#[derive(Debug)]
enum PrefixOperatorKind {
    Borrow,
    /// `&&expr`
    DoubleBorrow,
    Dereference,
    Not,

    /// `-` results in a negative value in the following expression.
    /// See: <https://doc.rust-lang.org/reference/expressions/operator-expr.html#negation-operators>
    Negative,

    /// `..=end` that matches all values where `x <= end`.
    /// See: <https://doc.rust-lang.org/core/ops/struct.RangeToInclusive.html>
    RangeInclusive,

    /// `..end` that matches all values where `x < end`.
    /// See: <https://doc.rust-lang.org/core/ops/struct.RangeTo.html>
    RangeExclusive,
}

impl<'a> PrefixOperator<'a> {
    pub(in crate::template::parser) fn parser() -> PrefixOperatorParser<'a> {
        PrefixOperatorParser {
            phantom_data: PhantomData,
        }
    }

    pub(super) fn cut_if_not_followed_by_expression(&self) -> bool {
        match self.kind {
            PrefixOperatorKind::Borrow
            | PrefixOperatorKind::DoubleBorrow
            | PrefixOperatorKind::Dereference
            | PrefixOperatorKind::Not
            | PrefixOperatorKind::Negative
            | PrefixOperatorKind::RangeInclusive => true,

            // The full range expression is this operator
            // without an expression after it
            // so this has to be recoverable
            // for that expression to be matched later.
            PrefixOperatorKind::RangeExclusive => false,
        }
    }

    /// Get the `Source` for the prefix operator.
    pub fn source(&self) -> &Source<'a> {
        self.source
    }
}

impl ToTokens for PrefixOperator<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        macro_rules! op {
            ($op:tt) => {{
                let span = self.source.span_token();
                quote_spanned! {span=> $op }
            }};
        }

        tokens.append_all(match self.kind {
            PrefixOperatorKind::Borrow => op!(&),
            PrefixOperatorKind::DoubleBorrow => op!(&&),
            PrefixOperatorKind::Dereference => op!(*),
            PrefixOperatorKind::Not => op!(!),
            PrefixOperatorKind::Negative => op!(-),
            PrefixOperatorKind::RangeInclusive => op!(..=),
            PrefixOperatorKind::RangeExclusive => op!(..),
        });
    }
}

pub(in crate::template::parser) struct PrefixOperatorParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PrefixOperatorParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = PrefixOperator<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, token) = alt((
            take(TokenKind::Ampersand),
            take(TokenKind::And),
            take(TokenKind::Asterisk),
            take(TokenKind::Exclamation),
            take(TokenKind::Minus),
            take(TokenKind::RangeInclusive),
            take(TokenKind::RangeExclusive),
            #[cfg(feature = "_unreachable")]
            take(TokenKind::Equal),
        ))
        .parse(tokens)?;

        let kind = match token.kind() {
            TokenKind::Ampersand => PrefixOperatorKind::Borrow,
            TokenKind::And => PrefixOperatorKind::DoubleBorrow,
            TokenKind::Asterisk => PrefixOperatorKind::Dereference,
            TokenKind::Exclamation => PrefixOperatorKind::Not,
            TokenKind::Minus => PrefixOperatorKind::Negative,
            TokenKind::RangeInclusive => PrefixOperatorKind::RangeInclusive,
            TokenKind::RangeExclusive => PrefixOperatorKind::RangeExclusive,
            _ => {
                internal_error!(
                    token.source().span_token().unwrap(),
                    "Unhandled prefix operator"
                );
            }
        };

        Ok((
            tokens,
            PrefixOperator {
                source: token.source(),
                kind,
            },
        ))
    }
}
