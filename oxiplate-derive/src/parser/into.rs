use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Builds a parser that converts `Ok(F)` to `Ok(T)` via `Into::into()`.
///
/// ```rust,ignore
/// let (tokens, token) = into(
///     take(TokenKind::StaticText),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn into<'a, K, P, O>(parser: P) -> Into<'a, K, P, O>
where
    O: std::convert::From<<P as Parser<'a>>::Output>,
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Into {
        parser,
        phantom: PhantomData,
        phantom_t: PhantomData,
    }
}

pub(crate) struct Into<'a, K, P, O>
where
    O: std::convert::From<<P as Parser<'a>>::Output>,
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: P,
    phantom: PhantomData<&'a O>,
    phantom_t: PhantomData<K>,
}

impl<'a, K, P, O> Parser<'a> for Into<'a, K, P, O>
where
    O: std::convert::From<<P as Parser<'a>>::Output>,
    K: Debug + PartialEq + Eq + 'a,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = O;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        self.parser
            .parse(tokens)
            .map(|(tokens, output)| (tokens, output.into()))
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
