use std::marker::PhantomData;

use super::prelude::*;
use crate::parser::Never;

pub(in crate::config::parser) fn newline_or_eof<'a>() -> NewlineOrEofParser<'a> {
    NewlineOrEofParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::config::parser) struct NewlineOrEofParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for NewlineOrEofParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = &'a Source<'a>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        if tokens.is_empty() {
            let eof = tokens.eof().source();
            return Ok((tokens, eof));
        }

        let (tokens, token) = tokens.take()?;

        match token.kind() {
            TokenKind::Newline => (),
            _ => {
                return Err(Error::recoverable(
                    format!(r"Expected a newline (`\n` or `\r\n`), found: {token:#?}"),
                    token.source().clone(),
                ));
            }
        }

        Ok((tokens, token.source()))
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
