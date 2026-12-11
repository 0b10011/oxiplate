use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Builds a parser that turns a recoverable error into an unrecoverable one.
///
/// Wraps recoverable errors with an unrecoverable one
/// that uses the provided error message.
///
/// ```rust,ignore
/// let (tokens, token) = cut(
///     "Expected static text",
///     take(TokenKind::StaticText),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn cut<'a, K, P>(message: &'static str, parser: P) -> Cut<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Cut {
        message,
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Cut<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    message: &'static str,
    parser: P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a, K, P> Parser<'a> for Cut<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = <P as Parser<'a>>::Output;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        match self.parser.parse(tokens) {
            Err(err) if err.is_recoverable() => Err(Error::Unrecoverable {
                message: self.message.to_string(),
                source: err.source().clone(),
                is_eof: err.is_eof(),
                previous_error: Some(Box::new(err)),
            }),
            result => result,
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
