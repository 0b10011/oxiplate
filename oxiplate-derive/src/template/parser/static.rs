use super::Item;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

#[derive(Debug)]
pub(crate) struct Static<'a>(pub &'a str, pub Source<'a>);

impl<'a> ToTokensWithState<'a> for Static<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        // Skip static content completely
        // if a block is specified
        // and the content isn't part of it.
        if !state.should_output() {
            return (quote! {}, EstimatedLength::new(0));
        }

        let text = &self.0;
        let span = self.1.span_token();
        (
            quote_spanned! { span => #text },
            EstimatedLength::new(text.len()),
        )
    }
}

/// Type of static text.
#[derive(Debug)]
pub(crate) enum StaticType {
    /// One or more whitespace characters.
    /// Tracked separately to allow for it
    /// to appear in the top level when extending templates.
    Whitespace,

    /// Plain text that may contain whitespace.
    Text,
}

pub(in crate::template::parser) fn parse_static<'a>() -> StaticParser<'a> {
    StaticParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct StaticParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for StaticParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = &'a Token<'a>;
    type Output = Vec<Item<'a>>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        alt((
            take(TokenKind::StaticText),
            take(TokenKind::StaticWhitespace),
        ))
    }

    #[inline]
    fn convert(&self, item: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(vec![Item::Static(
            Static(item.source().as_str(), item.source().clone()),
            if let TokenKind::StaticWhitespace = *item.kind() {
                StaticType::Whitespace
            } else {
                StaticType::Text
            },
        )])
    }
}
