use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};

/// Builds a parser that matches the provided parser 0 or more times.
///
/// ```rust,ignore
/// let (tokens, token) = many0(
///     take(TokenKind::StaticText),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn many0<'a, K, P>(parser: P) -> Many0<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Many0 {
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Many0<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a, K, P> Parser<'a> for Many0<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = Vec<<P as Parser<'a>>::Output>;

    fn parse(&self, mut tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        let mut values = vec![];
        loop {
            match self.parser.parse(tokens.clone()) {
                Ok((remaining_tokens, output)) => {
                    tokens = remaining_tokens;
                    values.push(output);
                }
                Err(err) if err.is_recoverable() => break,
                Err(err) => return Err(err),
            }
        }

        Ok((tokens, values))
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
