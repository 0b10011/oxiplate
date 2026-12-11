use super::{Expression, expression};
use crate::template::parser::prelude::*;

/// Cow prefixed expression (`>expr`).
#[derive(Debug)]
pub(in crate::template::parser) struct Cow<'a> {
    prefix: Source<'a>,
    pub(super) expression: Box<Expression<'a>>,
}

impl<'a> Cow<'a> {
    pub(in crate::template::parser) fn new(
        prefix: Source<'a>,
        expression: Box<Expression<'a>>,
    ) -> Self {
        Self { prefix, expression }
    }

    /// Parses a cow prefixed expression (`>expr`).
    pub(in crate::template::parser) fn parser() -> CowParser<'a> {
        CowParser {
            phantom_data: PhantomData,
        }
    }

    /// Builds source for entire expression.
    pub fn source(&self) -> Source<'a> {
        self.prefix.clone().merge(
            &self.expression.source(),
            "Expression should follow whitespace",
        )
    }
}

impl<'a> ToTokensWithState<'a> for Cow<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        #[cfg_attr(not(feature = "_oxiplate"), allow(unused_variables))]
        let (expression, expression_length) = self.expression.to_tokens_with_state(state);
        let span = self.prefix.span_token();

        #[cfg(feature = "_oxiplate")]
        let expression = quote_spanned! {span=>
            ::oxiplate::private::CowStrWrapper::new((&&::oxiplate::private::ToCowStrWrapper::new(&(#expression))).to_cow_str())
        };

        #[cfg(not(feature = "_oxiplate"))]
        let expression = quote_spanned! {span=>
            compile_error!("Cow prefix requires the `oxiplate` library due to trait usage")
        };

        (expression, expression_length)
    }
}

impl<'a> From<Cow<'a>> for Expression<'a> {
    fn from(value: Cow<'a>) -> Self {
        Self::Cow(value)
    }
}

/// Parses a cow prefixed expression (`>expr`).
pub(in crate::template::parser) struct CowParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for CowParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = Cow<'a>;

    /// Parses a cow prefixed expression (`>expr`).
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, (prefix, expression)) = (
            take(TokenKind::GreaterThan),
            cut(
                "Expected an expression after cow prefix (`>`)",
                expression(false),
            ),
        )
            .parse(tokens)?;

        Ok((
            tokens,
            Cow {
                prefix: prefix.source().clone(),
                expression: Box::new(expression),
            },
        ))
    }
}
