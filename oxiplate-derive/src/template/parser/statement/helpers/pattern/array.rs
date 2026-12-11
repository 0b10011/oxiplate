use std::collections::HashSet;

use super::Pattern;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

#[derive(Debug)]
pub(crate) struct Array<'a> {
    /// `Source` is the trailing comma.
    values: Vec<(Pattern<'a>, Source<'a>)>,
    last_value: Option<Box<Pattern<'a>>>,
    /// `..`
    #[allow(dead_code)]
    remaining: Option<Source<'a>>,
    source: Source<'a>,
}

impl<'a> Array<'a> {
    pub(in crate::template::parser) fn parser() -> ArrayParser<'a> {
        ArrayParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        &self.source
    }

    pub fn get_variables(&'a self) -> HashSet<&'a str> {
        let mut vars = HashSet::new();

        for (value, _comma) in &self.values {
            vars.extend(value.get_variables());
        }

        if let Some(last_value) = &self.last_value {
            vars.extend(last_value.get_variables());
        }

        vars
    }
}

impl<'a> ToTokensWithState<'a> for Array<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut tokens = TokenStream::new();
        let mut estimated_length = EstimatedLength::new(0);

        for (value, comma) in &self.values {
            let comma_span = comma.span_token();
            let comma = quote_spanned! {comma_span=> , };
            let (value, value_estimated_length) = value.to_tokens_with_state(state);
            tokens.append_all([value, comma]);
            estimated_length += value_estimated_length;
        }

        if let Some(last_value) = &self.last_value {
            let (last_value, last_value_estimated_length) = last_value.to_tokens_with_state(state);
            estimated_length += last_value_estimated_length;
            tokens.append_all(last_value);
        }

        let span = self.source.span_token();

        (quote_spanned! {span=> [#tokens] }, estimated_length)
    }
}

impl<'a> From<Array<'a>> for Pattern<'a> {
    fn from(value: Array<'a>) -> Self {
        Pattern::Array(value)
    }
}

pub(in crate::template::parser) struct ArrayParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ArrayParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        (
            Vec<(Pattern<'a>, &'a Token<'a>)>,
            Option<Pattern<'a>>,
            &'a Token<'a>,
        ),
    );
    type Output = Array<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::OpenBracket),
            cut(
                "Expected a pattern or `]`",
                (
                    many0((
                        Pattern::parser(),
                        context("Expected `,`", take(TokenKind::Comma)),
                    )),
                    ignore_recoverable_errors(Pattern::parser()),
                    take(TokenKind::CloseBracket),
                ),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (open_bracket, (fields_and_commas, last_field, close_bracket)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let mut source = open_bracket.source().clone();

        let mut values = Vec::with_capacity(fields_and_commas.len());
        for (field, comma) in fields_and_commas {
            source = source
                .merge(&field.source(), "Field expected")
                .merge(comma.source(), "Comma expected after previous field");
            values.push((field, comma.source().clone()));
        }

        let last_value = if let Some(last_field) = last_field {
            source = source.merge(&last_field.source(), "Field expected after comma");

            Some(Box::new(last_field))
        } else {
            None
        };

        source = source.merge(
            close_bracket.source(),
            "Closing brace expected after whitespace",
        );

        Ok(Array {
            values,
            last_value,
            remaining: None,
            source,
        })
    }
}
