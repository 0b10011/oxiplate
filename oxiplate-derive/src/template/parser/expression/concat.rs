use proc_macro2::Literal;

use super::{Expression, NestedExpression, expression};
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

#[derive(Debug)]
pub(crate) struct Concat<'a> {
    pub(super) first_expression: Box<Expression<'a>>,
    pub(super) additional_expressions: Vec<(Source<'a>, Expression<'a>)>,
}

impl<'a> Concat<'a> {
    /// Parser for concat expressions.
    pub(in crate::template::parser) fn parser() -> ConcatParser<'a> {
        ConcatParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> Source<'a> {
        let mut source: Source<'a> = self.first_expression.source();

        #[cfg(feature = "_unreachable")]
        let _ = source.clone().merge(
            &self.first_expression.source(),
            "Concat source merging intentionally broken when `_unreachable` is turned on for \
             `span_full()` test coverage",
        );

        for (tilde, expression) in &self.additional_expressions {
            source = source
                .merge(tilde, "Tilde should follow leading whitespace")
                .merge(
                    &expression.source(),
                    "Expression should follow trailing whitespace",
                );
        }

        source
    }
}

impl<'a> ToTokensWithState<'a> for Concat<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut format_tokens = vec![];
        let mut argument_tokens = vec![];
        let mut estimated_length = EstimatedLength::new(0);
        let mut expressions = Vec::with_capacity(self.additional_expressions.len() + 1);
        expressions.push(self.first_expression.as_ref());
        for (_tilde, expression) in &self.additional_expressions {
            expressions.push(expression);
        }

        for expression in expressions {
            if let Expression::String(string) = expression {
                estimated_length += EstimatedLength::new(string.as_str().len());
                let mut literal = Literal::string(string.as_str());
                literal.set_span(string.source().span_token());
                format_tokens.push(quote! { #literal });
            } else {
                let span = expression.source().span_token();
                format_tokens.push(quote_spanned! {span=> "{}" });
                let (expression, expression_length) = expression.to_tokens_with_state(state);
                estimated_length += expression_length;
                argument_tokens.push(quote!(#expression));
            }
        }

        let span = self.source().span_token();
        let format_concat_tokens = quote_spanned! {span=> concat!(#(#format_tokens),*) };
        format_tokens.clear();

        if argument_tokens.is_empty() {
            (format_concat_tokens, estimated_length)
        } else {
            (
                quote_spanned! {span=> format!(#format_concat_tokens, #(#argument_tokens),*) },
                estimated_length,
            )
        }
    }
}

/// Parser for concat expressions.
pub(in crate::template::parser) struct ConcatParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ConcatParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Vec<(&'a Token<'a>, Expression<'a>)>;
    type Output = Box<NestedExpression<'a>>;

    /// Parser for concat expressions.
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        many1((
            take(TokenKind::Tilde),
            cut("Expected an expression after `~`", expression(false)),
        ))
    }

    #[inline]
    fn convert(&self, concats: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let callback = Box::new(|left: Expression<'a>| {
            Expression::Concat(Concat {
                first_expression: Box::new(left),
                additional_expressions: concats
                    .into_iter()
                    .map(|(tilde, expression)| (tilde.source().clone(), expression))
                    .collect(),
            })
        });

        Ok(callback)
    }
}
