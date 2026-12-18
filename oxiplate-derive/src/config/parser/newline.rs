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

impl<'a> BasicParser<'a> for NewlineParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = &'a Token<'a>;
    type Output = Item<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        take(TokenKind::Newline)
    }

    #[inline]
    fn convert(&self, newline: Self::IntermediateOutput) -> Self::Output {
        Item::Newline(newline.source().clone())
    }
}
