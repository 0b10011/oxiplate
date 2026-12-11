use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Error, Never, Parser, Res, TokenSlice};
use crate::tokenizer::Token;

/// Builds a parser that matches the next token's kind.
///
/// ```rust,ignore
/// let (tokens, token) = take(TokenKind::StaticText).parse(tokens)?;
/// ```
#[inline]
pub(crate) fn take<'a, K: Debug + PartialEq + Eq>(expected_token_kind: K) -> Take<'a, K> {
    Take {
        expected_token_kind,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Take<'a, K> {
    expected_token_kind: K,
    phantom_data: PhantomData<&'a ()>,
}

impl<'a, K: Debug + PartialEq + Eq + 'a> Parser<'a> for Take<'a, K> {
    type TokenKind = K;
    type IntermediateOutput = Option<()>;
    type Output = &'a Token<'a, K>;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        let (tokens, token) = tokens.take()?;

        if *token.kind() == self.expected_token_kind {
            Ok((tokens, token))
        } else {
            Err(Error::Recoverable {
                message: format!(
                    "Expected token kind `{:?}`, found `{:?}`",
                    self.expected_token_kind,
                    token.kind()
                ),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            })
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
