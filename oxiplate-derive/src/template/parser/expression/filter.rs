use super::arguments::{ArgumentsGroup, arguments};
use super::{Expression, Identifier, NestedExpression};
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// `expr | filter(args)`
#[derive(Debug)]
pub(in crate::template::parser) struct Filter<'a> {
    name: Identifier<'a>,
    pub(super) expression: Expression<'a>,
    vertical_bar: Source<'a>,
    cow_prefix: Option<Source<'a>>,
    arguments: Option<Box<ArgumentsGroup<'a>>>,
}

impl<'a> Filter<'a> {
    /// Parses filters (`expr | filter()`).
    pub(in crate::template::parser) fn parser() -> FilterParser<'a> {
        FilterParser {
            phantom_data: PhantomData,
        }
    }

    /// Builds source for entire expression.
    pub fn source(&self) -> Source<'a> {
        self.expression
            .source()
            .merge(
                &self.vertical_bar,
                "Vertical bar should follow leading whitespace",
            )
            .merge_some(
                self.cow_prefix.as_ref(),
                "Cow prefix should follow whitespace",
            )
            .merge(self.name.source(), "Filter name should follow whitespace")
            .merge_some(
                self.arguments
                    .as_deref()
                    .map(ArgumentsGroup::source)
                    .as_ref(),
                "Arguments should follow trailing whitespace",
            )
    }
}

impl<'a> ToTokensWithState<'a> for Filter<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let (expression, estimated_length) = self.expression.to_tokens_with_state(state);
        let mut argument_tokens = expression;

        let arguments = if let Some(arguments) = &self.arguments {
            if let Some((first_argument, remaining_arguments, _trailing_comma)) =
                &arguments.arguments
            {
                // First argument
                let comma_span = self.vertical_bar.span_token();
                argument_tokens.append_all(quote_spanned! {comma_span=> , });
                argument_tokens.append_all(first_argument.to_tokens_with_state(state).0);

                // Remaining arguments
                for (comma, expression) in remaining_arguments {
                    let comma_span = comma.span_token();
                    argument_tokens.append_all(quote_spanned! {comma_span=> , });
                    argument_tokens.append_all(expression.to_tokens_with_state(state).0);
                }
            }

            let mut group =
                proc_macro2::Group::new(proc_macro2::Delimiter::Parenthesis, argument_tokens);
            group.set_span(self.source().span_token());
            group.to_token_stream()
        } else {
            let mut group =
                proc_macro2::Group::new(proc_macro2::Delimiter::Parenthesis, argument_tokens);
            group.set_span(self.name.source().span_token());
            group.to_token_stream()
        };

        let name = &self.name;
        let span = self.name.source().span_token();
        if let Some(cow_prefix) = &self.cow_prefix {
            let span = cow_prefix.span_token();

            if cfg!(feature = "_oxiplate") {
                (
                    quote_spanned! {span=>
                        ::oxiplate::private::CowStrWrapper::new(
                            (
                                &&::oxiplate::private::ToCowStrWrapper::new(
                                    &(filters_for_oxiplate::#name #arguments)
                                )
                            ).to_cow_str()
                        )
                    },
                    estimated_length,
                )
            } else {
                (
                    quote_spanned! {span=>
                        compile_error!("Cow prefix requires the `oxiplate` library due to trait usage")
                    },
                    EstimatedLength::new(0),
                )
            }
        } else {
            (
                quote_spanned! {span=>
                    filters_for_oxiplate::#name #arguments
                },
                estimated_length,
            )
        }
    }
}

/// Parses filters (`expr | filter()`).
pub(in crate::template::parser) struct FilterParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> BasicParser<'a> for FilterParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        Option<&'a Token<'a>>,
        Identifier<'a>,
        Option<ArgumentsGroup<'a>>,
    );
    type Output = Box<NestedExpression<'a>>;

    /// Parses filters (`expr | filter()`).
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::VerticalBar),
            ignore_recoverable_errors(take(TokenKind::GreaterThan)),
            cut("Expected a filter name", Identifier::parser()),
            ignore_recoverable_errors(arguments()),
        )
    }

    #[inline]
    fn convert(
        &self,
        (vertical_bar, cow_prefix, name, arguments): Self::IntermediateOutput,
    ) -> Self::Output {
        Box::new(move |expression: Expression<'a>| {
            Expression::Filter(Box::new(Filter {
                name,
                expression,
                vertical_bar: vertical_bar.source().clone(),
                cow_prefix: cow_prefix.map(|token| token.source().clone()),
                arguments: arguments.map(Box::new),
            }))
        })
    }
}
