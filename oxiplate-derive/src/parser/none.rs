use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Generates `None` without consuming any tokens.
///
/// ```rust,ignore
/// let (tokens, (optional_static_text, static_whitespace)) = alt((
///     (some(take(TokenKind::StaticText)), take(TokenKind::StaticWhitespace)),
///     (none(), take(TokenKind::StaticWhitespace))
/// )).parse(tokens)?;
/// ```
pub(crate) fn none<K, P>() -> None<K, P> {
    None {
        phantom_kind: PhantomData,
        phantom_output: PhantomData,
    }
}

pub(crate) struct None<K, P> {
    phantom_kind: PhantomData<K>,
    phantom_output: PhantomData<P>,
}

impl<'a, K, P> Parser<'a> for None<K, P>
where
    K: Debug + PartialEq + Eq + 'a,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = Option<P>;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        Ok((tokens, Option::None))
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
