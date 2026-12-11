use crate::parser::Never;
use crate::template::parser::expression::KeywordParser;
use crate::template::parser::expression::trait_bounds::trait_bound::TraitBound;
use crate::template::parser::expression::types::no_bounds::TypeNoBounds;
use crate::template::parser::prelude::*;

/// See: <https://doc.rust-lang.org/reference/types/trait-object.html#railroad-TraitObjectTypeOneBound>
#[derive(Debug)]
pub(in crate::template::parser) enum TraitObjectTypeOneBound<'a> {
    Static {
        bounds: TraitBound<'a>,
    },
    Dynamic {
        r#dyn: Source<'a>,
        bounds: Option<TraitBound<'a>>,
    },
}

impl<'a> TraitObjectTypeOneBound<'a> {
    /// See: <https://doc.rust-lang.org/reference/types/trait-object.html#railroad-TraitObjectTypeOneBound>
    pub(in crate::template::parser) fn parser() -> TraitObjectTypeOneBoundParser<'a> {
        TraitObjectTypeOneBoundParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn source(&self) -> Source<'a> {
        match self {
            Self::Static { bounds } => bounds.source(),
            Self::Dynamic { r#dyn, bounds } => r#dyn.clone().merge_some(
                bounds.as_ref().map(TraitBound::source).as_ref(),
                "Bounds expected after `dyn`",
            ),
        }
    }
}

impl<'a> ToTokensWithState<'a> for TraitObjectTypeOneBound<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        match self {
            Self::Static { bounds } => bounds.to_tokens_with_state(state),
            Self::Dynamic {
                r#dyn,
                bounds: None,
            } => {
                let span = r#dyn.span_token();

                (quote_spanned! {span=> dyn }, EstimatedLength::new(0))
            }
            Self::Dynamic {
                r#dyn,
                bounds: Some(bounds),
            } => {
                let span = r#dyn.span_token();

                let bounds = bounds.to_tokens_with_state(state).0;

                (
                    quote_spanned! {span=> dyn #bounds },
                    EstimatedLength::new(0),
                )
            }
        }
    }
}

impl<'a> From<TraitObjectTypeOneBound<'a>> for TypeNoBounds<'a> {
    fn from(value: TraitObjectTypeOneBound<'a>) -> Self {
        Self::TraitObjectOneBound(value)
    }
}

/// See: <https://doc.rust-lang.org/reference/types/trait-object.html#railroad-TraitObjectTypeOneBound>
pub(in crate::template::parser) struct TraitObjectTypeOneBoundParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TraitObjectTypeOneBoundParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = TraitObjectTypeOneBound<'a>;

    /// See: <https://doc.rust-lang.org/reference/types/trait-object.html#railroad-TraitObjectTypeOneBound>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, r#dyn) =
            ignore_recoverable_errors(into(KeywordParser::new("dyn"))).parse(tokens)?;

        if let Some(r#dyn) = r#dyn {
            let (tokens, bounds) = ignore_recoverable_errors(TraitBound::parser()).parse(tokens)?;
            return Ok((tokens, TraitObjectTypeOneBound::Dynamic { r#dyn, bounds }));
        }

        let (tokens, bounds) = TraitBound::parser().parse(tokens)?;

        Ok((tokens, TraitObjectTypeOneBound::Static { bounds }))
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
