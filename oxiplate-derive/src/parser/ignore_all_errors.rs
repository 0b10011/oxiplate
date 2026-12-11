use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Builds a parser that matches the provided parser
/// while ignoring recoverable and non-recoverable errors.
/// Useful when parsers may conflict with eachother.
///
/// ```rust,ignore
/// let (tokens, token) = ignore_all_errors(
///     cut("Unrecoverable error will be ignored", take(TokenKind::StaticText)),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn ignore_all_errors<'a, K, P>(parser: P) -> Opt<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Opt {
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Opt<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a, K, P> Parser<'a> for Opt<'a, K, P>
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
            Err(_) => Ok((tokens, None)),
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
