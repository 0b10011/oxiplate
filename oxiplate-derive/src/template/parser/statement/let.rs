use std::collections::HashSet;

use super::helpers::pattern::Pattern;
use super::{State, Statement, StatementKind};
use crate::template::parser::expression::{Expression, Keyword, KeywordParser, expression};
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// `let` statement for saving values to variables.
#[derive(Debug)]
pub(crate) struct Let<'a> {
    /// `let` or `set` keyword
    keyword: Keyword<'a>,

    /// Pattern for destructuring
    pattern: Box<Pattern<'a>>,

    /// `=` operator
    operator: Source<'a>,

    /// Value to save to the variable
    expr: Box<Expression<'a>>,

    /// Source for the entire statement
    source: Source<'a>,
}

impl<'a> Let<'a> {
    /// Attempt to parse a `let` statement from the current input.
    pub(in crate::template::parser) fn parser() -> LetParser<'a> {
        LetParser {
            phantom_data: PhantomData,
        }
    }

    /// Get the `Source` for the statement.
    pub fn source(&self) -> &Source<'a> {
        &self.source
    }

    /// Get variable names.
    pub fn variables(&'a self) -> HashSet<&'a str> {
        self.pattern.get_variables()
    }
}

impl<'a> ToTokensWithMutState<'a> for Let<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let span = self.source.span_token();

        // Output keyword should always be `let`,
        // but the parsed keyword could be `let` or `set`.
        let keyword = {
            let span = self.keyword.source().span_token();
            quote_spanned! {span=> let }
        };

        let (pattern, _estimated_length) = self.pattern.to_tokens_with_state(state);
        let operator_span = self.operator.span_token();
        let operator = quote_spanned! {operator_span=> = };
        let (expr, _estimated_length) = self.expr.to_tokens_with_state(state);

        (
            quote_spanned! {span=> #keyword #pattern #operator #expr; },
            EstimatedLength::new(0),
        )
    }
}

impl<'a> From<Let<'a>> for Statement<'a> {
    fn from(value: Let<'a>) -> Self {
        Statement {
            source: value.source().clone(),
            kind: StatementKind::Let(value),
        }
    }
}

/// Attempt to parse a `let` statement from the current input.
pub(in crate::template::parser) struct LetParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> BasicParser<'a> for LetParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Pattern<'a>, &'a Token<'a>, Expression<'a>);
    type Output = Let<'a>;

    /// Attempt to parse a `let` statement from the current input.
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            alt((KeywordParser::new("let"), KeywordParser::new("set"))),
            cut("Expected a pattern", Pattern::parser()),
            cut("Expected `=`", take(TokenKind::Equal)),
            cut("Expected an expression after `=`", expression(true)),
        )
    }

    #[inline]
    fn convert(
        &self,
        (keyword, pattern, operator, expr): Self::IntermediateOutput,
    ) -> Self::Output {
        let source = keyword
            .source()
            .clone()
            .merge(
                &pattern.source(),
                "Variable name expected after `let` or `set`",
            )
            .merge(operator.source(), "`=` expected after variable name")
            .merge(&expr.source(), "Expression expected after expression");

        Let {
            keyword,
            pattern: Box::new(pattern),
            operator: operator.source().clone(),
            expr: Box::new(expr),
            source,
        }
    }
}
