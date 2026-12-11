use super::trait_bound_inner::TraitBoundInner;
use crate::parser::Never;
use crate::template::parser::prelude::*;

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-TraitBound>
#[derive(Debug)]
pub(crate) enum TraitBound<'a> {
    Standalone(TraitBoundInner<'a>),
    Parenthesized {
        trait_bound: TraitBoundInner<'a>,
        source: Source<'a>,
    },
}

impl<'a> TraitBound<'a> {
    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-TraitBound>
    pub(in crate::template::parser) fn parser() -> TraitBoundParser<'a> {
        TraitBoundParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> Source<'a> {
        match self {
            Self::Standalone(trait_bound) => trait_bound.source(),
            Self::Parenthesized {
                trait_bound: _,
                source,
            } => source.clone(),
        }
    }
}

impl<'a> ToTokensWithState<'a> for TraitBound<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        match self {
            Self::Standalone(trait_bound) => trait_bound.to_tokens_with_state(state),
            Self::Parenthesized {
                trait_bound,
                source,
            } => {
                let span = source.span_token();
                let trait_bound = trait_bound.to_tokens_with_state(state).0;
                (
                    quote_spanned! {span=> ( #trait_bound ) },
                    EstimatedLength::new(0),
                )
            }
        }
    }
}

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-TraitBound>
pub(in crate::template::parser) struct TraitBoundParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TraitBoundParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = TraitBound<'a>;

    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-TraitBound>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, result) = ignore_recoverable_errors((
            take(TokenKind::OpenParenthese),
            TraitBoundInner::parser(),
            take(TokenKind::CloseParenthese),
        ))
        .parse(tokens)?;

        let (tokens, trait_bound) = if let Some((open, trait_bound, close)) = result {
            let source = open
                .source()
                .clone()
                .merge(
                    &trait_bound.source(),
                    "Inner trait bound expected after `(`",
                )
                .merge(close.source(), "`)` expected after inner trait bound");

            (
                tokens,
                TraitBound::Parenthesized {
                    trait_bound,
                    source,
                },
            )
        } else {
            let (tokens, trait_bound) = TraitBoundInner::parser().parse(tokens)?;

            (tokens, TraitBound::Standalone(trait_bound))
        };

        Ok((tokens, trait_bound))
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
