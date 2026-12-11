use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice, many0};

/// Builds a parser that matches the provided parser 1 or more times.
///
/// ```rust,ignore
/// let (tokens, token) = many1(
///     take(TokenKind::StaticText),
/// )
/// .parse(tokens)?;
/// ```
pub(crate) fn many1<'a, K, P>(parser: P) -> Many1<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Many1 {
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Many1<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a, K, P> Parser<'a> for Many1<'a, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = Vec<<P as Parser<'a>>::Output>;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        let (tokens, values) = many0(&self.parser).parse(tokens)?;

        if values.is_empty() {
            let (_, token) = tokens.take()?;
            return Err(Error::Recoverable {
                message: "Expected to match at least 1".to_string(),
                source: token.source().to_owned(),
                previous_error: None,
                is_eof: false,
            });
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

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #[test]
    #[should_panic = "Expected static text"]
    fn test_with_cut() {
        use crate::parser::{Parser as _, cut, take};
        use crate::source::test_source;
        use crate::template::TokenKind;
        use crate::tokenizer::{Eof, Token, TokenSlice};

        test_source!(source = "Hello world");
        test_source!(source2 = "&");

        super::many1(cut("Expected static text", take(TokenKind::StaticText)))
            .parse(TokenSlice::new(
                &[
                    Ok(Token::new(TokenKind::StaticText, &source, None)),
                    Ok(Token::new(TokenKind::Ampersand, &source2, None)),
                ],
                &Eof::for_test(source),
            ))
            .unwrap();
    }
}
