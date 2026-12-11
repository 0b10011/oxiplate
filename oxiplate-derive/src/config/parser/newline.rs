use std::marker::PhantomData;

use super::item::Item;
use super::prelude::*;

pub(in crate::config::parser) fn newline<'a>() -> NewlineParser<'a> {
    NewlineParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::config::parser) struct NewlineParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for NewlineParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = Item<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, newline) = take(TokenKind::Newline).parse(tokens)?;

        Ok((tokens, Item::Newline(newline.source().clone())))
    }
}
