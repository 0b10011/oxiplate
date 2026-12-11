use super::lifetime::Lifetime;
use crate::parser::Never;
use crate::template::parser::prelude::*;

/// Between `first_bounds` and `last_bound`,
/// there should always be at least one bound.
///
/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-LifetimeBounds>
#[derive(Debug)]
pub(crate) struct LifetimeBounds<'a> {
    /// `Source` is a plus sign (`+`)
    first_bounds: Vec<(Lifetime<'a>, Source<'a>)>,
    last_bound: Option<Lifetime<'a>>,
}

impl<'a> LifetimeBounds<'a> {
    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-LifetimeBounds>
    pub(in crate::template::parser) fn parser() -> LifetimeBoundsParser<'a> {
        LifetimeBoundsParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> Source<'a> {
        let mut source = None;

        for (bound, plus) in &self.first_bounds {
            source = Some(
                bound
                    .source()
                    .append_to_some(source, "Bound expected")
                    .merge(plus, "`+` expected after bound"),
            );
        }

        if let Some(bound) = &self.last_bound {
            source = Some(bound.source().append_to_some(source, "Bound expected"));
        }

        source.expect(
            "`Bounds` should always contain at least one bound, therefore a `Source` should \
             always be present",
        )
    }
}

impl<'a> ToTokensWithState<'a> for LifetimeBounds<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut tokens = TokenStream::new();

        for (bound, plus) in &self.first_bounds {
            tokens.append_all(bound.to_tokens_with_state(state).0);
            let span = plus.span_token();
            tokens.append_all(quote_spanned! {span=> + });
        }

        if let Some(bound) = &self.last_bound {
            tokens.append_all(bound.to_tokens_with_state(state).0);
        }

        (tokens, EstimatedLength::new(0))
    }
}

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-LifetimeBounds>
pub(in crate::template::parser) struct LifetimeBoundsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for LifetimeBoundsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = LifetimeBounds<'a>;

    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-LifetimeBounds>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, (first_bounds, last_bound)) = (
            many0((Lifetime::parser(), into(take(TokenKind::Plus)))),
            ignore_recoverable_errors(Lifetime::parser()),
        )
            .parse(tokens)?;

        if first_bounds.is_empty() && last_bound.is_none() {
            return context("Expected one or more bounds", fail()).parse(tokens);
        }

        Ok((
            tokens,
            LifetimeBounds {
                first_bounds,
                last_bound,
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
