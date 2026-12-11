use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Builds a parser that matches the provided parser
/// while ignoring recoverable errors.
///
/// ```rust,ignore
/// let (tokens, token) = ignore_recoverable_errors(
///     take(TokenKind::StaticText),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn ignore_recoverable_errors<'a, K, P>(parser: P) -> IgnoreRecoverableErrors<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    IgnoreRecoverableErrors {
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct IgnoreRecoverableErrors<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a, K, P> Parser<'a> for IgnoreRecoverableErrors<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = Option<<P as Parser<'a>>::Output>;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        match self.parser.parse(tokens.clone()) {
            Ok((tokens, output)) => Ok((tokens, Some(output))),
            Err(err) if err.is_recoverable() => Ok((tokens, None)),
            Err(err) => Err(err),
        }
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
