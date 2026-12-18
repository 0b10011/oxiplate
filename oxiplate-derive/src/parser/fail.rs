use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Parser, Res, TokenSlice};

/// Builds a parser that always returns an error.
///
/// ```rust,ignore
/// let (tokens, token) = cut(
///     "Parser not expected to be called",
///     fail(),
/// )
/// .parse(tokens)?;
/// ```
#[allow(dead_code)]
pub(crate) fn fail<K, O>() -> Fail<K, O> {
    Fail {
        phantom_data: PhantomData,
    }
}

pub(crate) struct Fail<K, O> {
    phantom_data: PhantomData<(K, O)>,
}

impl<'a, K, O> Parser<'a> for Fail<K, O>
where
    K: Debug + PartialEq + Eq,
{
    type TokenKind = K;
    type Output = O;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        let source = match tokens.clone().take() {
            Ok((_tokens, token)) => token.source().clone(),
            Err(token_error) => token_error.source().clone(),
        };

        Err(Error::Recoverable {
            message: "`fail()` called".to_string(),
            source,
            previous_error: None,
            is_eof: false,
        })
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use crate::parser::{Parser as _, take};
    use crate::source::test_source;
    use crate::template::TokenKind;
    use crate::tokenizer::{Eof, Token, TokenSlice};

    #[test]
    #[should_panic = "`fail()` called"]
    fn test_error_failure() {
        test_source!(source = "Hello world");

        (
            take(TokenKind::StaticText),
            super::fail::<TokenKind, String>(),
        )
            .parse(TokenSlice::new(
                &[Ok(Token::new(TokenKind::StaticText, &source, None))],
                &Eof::for_test(source),
            ))
            .unwrap();
    }

    #[test]
    #[should_panic = "`fail()` called"]
    fn test_success_failure() {
        test_source!(source = "Hello world");
        test_source!(source2 = "Goodbye world");

        (
            take(TokenKind::StaticText),
            super::fail::<TokenKind, String>(),
        )
            .parse(TokenSlice::new(
                &[
                    Ok(Token::new(TokenKind::StaticText, &source, None)),
                    Ok(Token::new(TokenKind::StaticText, &source2, None)),
                ],
                &Eof::for_test(source),
            ))
            .unwrap();
    }
}
