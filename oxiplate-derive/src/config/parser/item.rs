use std::marker::PhantomData;

use super::comment::comment;
use super::expression::{Expression, expression};
use super::newline::newline;
use super::prelude::*;
use super::table::table;

#[derive(Debug)]
pub(in crate::config::parser) enum Item<'a> {
    Comment(Source<'a>),
    Expression(Expression<'a>),
    Newline(Source<'a>),
}

impl<'a> Item<'a> {
    pub(in crate::config::parser) fn parser() -> ItemParser<'a> {
        ItemParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::config::parser) fn source(&self) -> &Source<'a> {
        match self {
            Self::Comment(source) | Self::Newline(source) => source,
            Self::Expression(expression) => expression.source(),
        }
    }
}

pub(in crate::config::parser) struct ItemParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ItemParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Self::Output;
    type Output = Item<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        alt((expression(), table(), comment(), newline()))
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(value)
    }
}
