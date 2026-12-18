use super::{Expression, expression};
use crate::parser::Never;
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
    type IntermediateOutput = (
        &'a Token<'a>,
        Vec<TupleItem<'a>>,
        Option<TupleItem<'a>>,
        &'a Token<'a>,
    );
    type Output = Tuple<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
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
    }

    #[inline]
    fn convert(
        &self,
        (open, leading_items, trailing_item, close): Self::IntermediateOutput,
    ) -> Self::Output {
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

        Tuple { items, source }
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
    type IntermediateOutput = (Expression<'a>, Option<&'a Token<'a>>);
    type Output = TupleItem<'a>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, (expression, comma)) = (
            context("Expected an expression", expression(true)),
            ignore_recoverable_errors(take(TokenKind::Comma)),
        )
            .parse(tokens)?;

        if self.require_comma && comma.is_none() {
            return Err(Error::Recoverable {
                message: "Comma expected after expression".to_string(),
                source: expression.source().clone(),
                is_eof: false,
                previous_error: None,
            });
        }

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

    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
            as Never<Self::TokenKind, Self::IntermediateOutput>
    }

    fn convert(&self, _value: Self::IntermediateOutput) -> Self::Output {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
    }
}
