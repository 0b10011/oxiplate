use super::{Expression, expression};
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

#[derive(Debug)]
pub(crate) struct Tuple<'a> {
    items: Vec<TupleItem<'a>>,
    source: Source<'a>,
}

impl<'a> Tuple<'a> {
    pub(in crate::template::parser) fn parser() -> TupleParser<'a> {
        TupleParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for Tuple<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut items = vec![];
        let span = self.source.span_token();
        let mut expression_length = EstimatedLength::new(usize::MAX);
        for item in &self.items {
            let (item, item_length) = item.to_tokens_with_state(state);
            items.push(item);
            expression_length = expression_length.min(item_length);
        }
        (quote_spanned! {span=> ( #(#items)* ) }, expression_length)
    }
}

impl<'a> From<Tuple<'a>> for Expression<'a> {
    fn from(value: Tuple<'a>) -> Self {
        Expression::Tuple(value)
    }
}

pub(in crate::template::parser) struct TupleParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TupleParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = Tuple<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, (open, leading_items, trailing_item, close)) = (
            take(TokenKind::OpenParenthese),
            context(
                "Expected at least one tuple item",
                many1(TupleItem::parser(true)),
            ),
            // Last tuple item doesn't need a comma after it,
            // but the first one does.
            ignore_recoverable_errors(TupleItem::parser(false)),
            context(
                "Expected `)` after tuple item",
                take(TokenKind::CloseParenthese),
            ),
        )
            .parse(tokens)?;

        let mut source = open.source().clone();

        let mut items = vec![];
        for item in leading_items {
            source = source.merge(&item.source, "Item should follow previous");
            items.push(item);
        }

        if let Some(trailing_item) = trailing_item {
            source = source.merge(&trailing_item.source, "Item should follow previous");
            items.push(trailing_item);
        }

        source = source.merge(close.source(), "`)` should follow item");

        Ok((tokens, Tuple { items, source }))
    }
}

#[derive(Debug)]
pub(in crate::template::parser) struct TupleItem<'a> {
    expression: Expression<'a>,
    comma: Option<Source<'a>>,
    source: Source<'a>,
}

impl<'a> TupleItem<'a> {
    pub(in crate::template::parser) fn parser(require_comma: bool) -> TupleItemParser<'a> {
        TupleItemParser {
            require_comma,
            phantom_data: PhantomData,
        }
    }
}

impl<'a> ToTokensWithState<'a> for TupleItem<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let (expression, expression_length) = self.expression.to_tokens_with_state(state);
        let comma = self.comma.clone().map_or_else(TokenStream::new, |comma| {
            let span = comma.span_token();
            quote_spanned! {span=> , }
        });
        (quote! { #expression #comma }, expression_length)
    }
}

pub(in crate::template::parser) struct TupleItemParser<'a> {
    require_comma: bool,
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TupleItemParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = TupleItem<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, (expression, comma)) = if self.require_comma {
            let (tokens, (expression, comma)) = (
                context("Expected an expression", expression(true)),
                context("Expected `,` after expression", take(TokenKind::Comma)),
            )
                .parse(tokens)?;

            (tokens, (expression, Some(comma)))
        } else {
            (
                context("Expected an expression", expression(true)),
                ignore_recoverable_errors(take(TokenKind::Comma)),
            )
                .parse(tokens)?
        };

        let source = expression
            .source()
            .merge_some(comma.map(Token::source), "Comma expected after expression");

        Ok((
            tokens,
            TupleItem {
                expression,
                comma: comma.map(|token| token.source().clone()),
                source,
            },
        ))
    }
}
