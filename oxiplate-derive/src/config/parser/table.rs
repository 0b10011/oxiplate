use std::collections::HashMap;
use std::marker::PhantomData;

use super::expression::{Expression, Key};
use super::item::Item;
use super::newline_or_eof::newline_or_eof;
use super::prelude::*;
use super::string::string;
use super::table_or_value::TableOrValue;

pub(in crate::config::parser) type Table<'a> = HashMap<&'a str, TableOrValue<'a>>;

pub(in crate::config::parser) fn table<'a>() -> TableParser<'a> {
    TableParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::config::parser) struct TableParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TableParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        Vec<(Key<'a>, &'a Token<'a>)>,
        Key<'a>,
        &'a Token<'a>,
        Source<'a>,
    );
    type Output = Item<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::BracketOpen),
            many0((into(string()), take(TokenKind::DotSeparator))),
            into(string()),
            take(TokenKind::BracketClose),
            cut(
                "Newline or end of file expected after expression",
                newline_or_eof(),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (open_bracket, ancestors, key, close_bracket, newline): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let mut ancestor_keys = Vec::with_capacity(ancestors.len());
        let mut ancestor_source = None;
        for (ancestor, dot) in ancestors {
            ancestor_source = Some(
                ancestor
                    .source()
                    .append_to_some(
                        ancestor_source,
                        "Ancestor expected after previous ancestory",
                    )
                    .merge(dot.source(), "`.` expected after ancestor"),
            );

            ancestor_keys.push(ancestor);
        }

        let source = open_bracket
            .source()
            .clone()
            .merge_some(ancestor_source.as_ref(), "Ancestors expected after `[`")
            .merge(key.source(), "Key expected after ancestors")
            .merge(close_bracket.source(), "`]` expected after key")
            .merge(newline, "Newline or end of file expected after comment");

        let expression = Expression::new(ancestor_keys, key, None, source);

        Ok((tokens, Item::Expression(expression)))
    }
}
