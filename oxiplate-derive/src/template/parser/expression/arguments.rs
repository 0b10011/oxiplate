use super::{Expression, expression};
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

pub(crate) type FirstArgument<'a> = Box<Expression<'a>>;
pub(crate) type RemainingArguments<'a> = Vec<(Source<'a>, Expression<'a>)>;

#[derive(Debug)]
pub(crate) struct ArgumentsGroup<'a> {
    open_paren: Source<'a>,
    pub(crate) arguments: Option<(
        FirstArgument<'a>,
        RemainingArguments<'a>,
        Option<Source<'a>>,
    )>,
    close_paren: Source<'a>,
}

impl<'a> ArgumentsGroup<'a> {
    /// Get the `Source` for the entire arguments group.
    pub fn source(&self) -> Source<'a> {
        let mut source = self.open_paren.clone();

        if let Some((first_argument, remaining_arguments, trailing_comma)) = &self.arguments {
            source = source.merge(&first_argument.source(), "Argument expected after previous");

            for (comma, expression) in remaining_arguments {
                source = source
                    .merge(comma, "Comma expected after expression")
                    .merge(&expression.source(), "Expression expected after comma");
            }

            source = source.merge_some(trailing_comma.as_ref(), "Comma expected after expression");
        }

        source = source.merge(
            &self.close_paren,
            "Closing parenthese expected after arguments",
        );

        source
    }
}

impl<'a> ToTokensWithState<'a> for ArgumentsGroup<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut tokens = TokenStream::new();

        if let Some((first_argument, remaining_arguments, _trailing_comma)) = &self.arguments {
            // First argument
            tokens.append_all(first_argument.to_tokens_with_state(state).0);

            // Remaining arguments
            for (comma, expression) in remaining_arguments {
                let comma_span = comma.span_token();
                tokens.append_all(quote_spanned! {comma_span=> , });
                tokens.append_all(expression.to_tokens_with_state(state).0);
            }
        }

        let mut group = proc_macro2::Group::new(proc_macro2::Delimiter::Parenthesis, tokens);
        group.set_span(self.source().span_token());
        (group.to_token_stream(), EstimatedLength::new(0))
    }
}

pub(in crate::template::parser) fn arguments<'a>() -> ArgumentsParser<'a> {
    ArgumentsParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ArgumentsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ArgumentsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        (
            Option<(
                Expression<'a>,
                Vec<(&'a Token<'a>, Expression<'a>)>,
                Option<&'a Token<'a>>,
            )>,
            &'a Token<'a>,
        ),
    );
    type Output = ArgumentsGroup<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::OpenParenthese),
            cut(
                "Expected comma-separated list of arguments followed by `)`",
                (
                    ignore_recoverable_errors((
                        expression(true),
                        many0((take(TokenKind::Comma), expression(true))),
                        ignore_recoverable_errors(take(TokenKind::Comma)),
                    )),
                    take(TokenKind::CloseParenthese),
                ),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (open_paren, (parsed_arguments, close_paren)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let arguments = if let Some((first_argument, parsed_remaining_arguments, trailing_comma)) =
            parsed_arguments
        {
            let mut remaining_arguments = Vec::new();
            for (comma, expression) in parsed_remaining_arguments {
                remaining_arguments.push((comma.source().clone(), expression));
            }

            Some((
                Box::new(first_argument),
                remaining_arguments,
                trailing_comma.map(|comma| comma.source().clone()),
            ))
        } else {
            None
        };

        Ok(ArgumentsGroup {
            open_paren: open_paren.source().clone(),
            arguments,
            close_paren: close_paren.source().clone(),
        })
    }
}
