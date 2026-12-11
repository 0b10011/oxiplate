use std::collections::HashSet;

use super::helpers::pattern::Pattern;
use super::{Statement, StatementKind};
use crate::template::parser::Item;
use crate::template::parser::expression::{Expression, Keyword, KeywordParser, expression};
use crate::template::parser::prelude::*;
use crate::template::parser::r#static::StaticType;
use crate::template::parser::template::Template;
use crate::template::tokenizer::Token;

#[derive(Debug)]
pub(crate) struct Match<'a> {
    expression: Expression<'a>,

    /// Errors for attempting to add items before the first case.
    errors: Template<'a>,
    cases: Vec<Case<'a>>,
    is_ended: bool,
}

impl<'a> Match<'a> {
    pub fn is_ended(&self) -> bool {
        self.is_ended
    }

    pub fn add_item(&mut self, item: Item<'a>) {
        if self.is_ended {
            internal_error!(
                item.source().span_token().unwrap(),
                "Attempted to add item to ended `match` statement",
            );
        }

        match item {
            Item::Statement(Statement {
                kind: StatementKind::Case(case),
                source: _,
            }) => {
                self.cases.push(case);
            }
            Item::Statement(Statement {
                kind: StatementKind::EndMatch,
                source: _,
            }) => {
                self.is_ended = true;
            }
            Item::Comment(_) | Item::Whitespace(_) | Item::Static(_, StaticType::Whitespace) => {
                if let Some(case) = self.cases.last_mut() {
                    case.add_item(item);
                } else {
                    // Discard comments and whitespace outside of a case
                }
            }
            Item::CompileError { .. } => {
                self.errors.0.push(item);
            }
            _ => {
                if let Some(case) = self.cases.last_mut() {
                    case.add_item(item);
                } else {
                    let error_source = item.source().clone();
                    let consumed_source = item.source().clone();
                    self.errors.0.push(Item::CompileError {
                        message: "Expected `case` or `endmatch` statement".to_string(),
                        error_source,
                        consumed_source,
                    });
                }
            }
        }
    }

    pub(in crate::template::parser) fn parser() -> MatchParser<'a> {
        MatchParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn parse_end() -> EndMatchParser<'a> {
        EndMatchParser {
            phantom_data: PhantomData,
        }
    }
}

impl<'a> ToTokensWithMutState<'a> for Match<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let mut tokens = TokenStream::new();
        let mut estimated_length = EstimatedLength::new(usize::MAX);

        let mut cases = TokenStream::new();
        for case in &self.cases {
            let (case, case_length) = case.to_tokens(state);
            estimated_length = estimated_length.min(case_length);
            cases.append_all(case);
        }

        let (expression, _expression_length) = self.expression.to_tokens_with_state(state);
        let (errors, _errors_length) = self.errors.to_tokens_with_mut_state(state);

        tokens.append_all(quote! { #errors match #expression { #cases } });

        (tokens, estimated_length)
    }
}

pub(in crate::template::parser) struct MatchParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for MatchParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Expression<'a>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("match"),
            cut("Expected an expression after `match`", expression(true)),
        )
    }

    #[inline]
    fn convert(
        &self,
        (statement, expression): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = statement
            .source()
            .clone()
            .merge(&expression.source(), "Expression expected after `match`");

        Ok(Statement {
            kind: StatementKind::Match(Match {
                expression,
                errors: Template(vec![]),
                cases: vec![],
                is_ended: false,
            }),
            source,
        })
    }
}

pub(in crate::template::parser) struct EndMatchParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for EndMatchParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("endmatch")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::EndMatch,
            source: output.source().clone(),
        })
    }
}

#[derive(Debug)]
pub(crate) struct Case<'a> {
    first_pattern: Pattern<'a>,
    additional_patterns: Vec<(Source<'a>, Pattern<'a>)>,
    guard: Option<Guard<'a>>,
    template: Template<'a>,
}

impl<'a> Case<'a> {
    #[cfg(test)]
    pub fn new_for_test(source: &'a Source<'a>) -> Self {
        Self {
            first_pattern: Pattern::new_for_test(source),
            additional_patterns: vec![],
            guard: None,
            template: Template(vec![]),
        }
    }

    pub(in crate::template::parser) fn parser() -> CaseParser<'a> {
        CaseParser {
            phantom_data: PhantomData,
        }
    }

    pub fn get_variables(&'a self) -> HashSet<&'a str> {
        let mut vars: HashSet<&'a str> = self.first_pattern.get_variables();

        for (_operator, pattern) in &self.additional_patterns {
            vars.extend(pattern.get_variables());
        }

        vars
    }

    pub fn to_tokens<'b: 'a>(&self, state: &mut State<'b>) -> BuiltTokens {
        let (mut tokens, _estimated_length) = self.first_pattern.to_tokens_with_state(state);

        state.local_variables.push_stack();

        for (operator, pattern) in &self.additional_patterns {
            let span = operator.span_token();
            let (pattern, _estimated_length) = pattern.to_tokens_with_state(state);
            tokens.append_all(quote_spanned! {span=> | #pattern });
        }

        state.local_variables.add(
            self.get_variables()
                .iter()
                .map(ToString::to_string)
                .collect(),
        );

        if let Some(guard) = &self.guard {
            let (guard, _estimated_length) = guard.to_tokens_with_state(state);
            tokens.append_all(guard);
        }

        let (template, estimated_length) = self.template.to_tokens_with_mut_state(state);
        tokens.append_all(quote! { => { #template } });

        state.local_variables.pop_stack();

        (tokens, estimated_length)
    }

    pub fn add_item(&mut self, item: Item<'a>) {
        self.template.0.push(item);
    }
}

pub(in crate::template::parser) struct CaseParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for CaseParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        Keyword<'a>,
        (
            Pattern<'a>,
            Vec<(&'a Token<'a>, Pattern<'a>)>,
            Option<Guard<'a>>,
        ),
    );
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("case"),
            cut(
                "Expected a match pattern after `case`",
                (
                    Pattern::parser(),
                    many0((take(TokenKind::VerticalBar), Pattern::parser())),
                    ignore_recoverable_errors(Guard::parser()),
                ),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (statement, (first_pattern, additional_patterns_and_separators, guard)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let mut source = statement
            .source()
            .clone()
            .merge(&first_pattern.source(), "Type expected after whitespace");

        let mut additional_patterns = Vec::with_capacity(additional_patterns_and_separators.len());
        for (operator, pattern) in additional_patterns_and_separators {
            source = source
                .merge(operator.source(), "`|` expected after previous pattern")
                .merge(&pattern.source(), "Pattern expected after `|`");

            additional_patterns.push((operator.source().clone(), pattern));
        }

        let guard = if let Some(guard) = guard {
            source = source.merge(guard.source(), "Guard expected after whitespace");
            Some(guard)
        } else {
            None
        };

        Ok(Statement {
            kind: StatementKind::Case(Case {
                first_pattern,
                additional_patterns,
                guard,
                template: Template(vec![]),
            }),
            source,
        })
    }
}

#[derive(Debug)]
/// See: <https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#adding-conditionals-with-match-guards>
pub(in crate::template::parser) struct Guard<'a> {
    if_tag: Source<'a>,
    expression: Expression<'a>,
    source: Source<'a>,
}

impl<'a> Guard<'a> {
    pub(in crate::template::parser) fn parser() -> GuardParser<'a> {
        GuardParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for Guard<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let if_span = self.if_tag.span_token();
        let (expression, _estimated_length) = self.expression.to_tokens_with_state(state);

        (
            quote_spanned! {if_span=> if #expression },
            EstimatedLength::new(0),
        )
    }
}

pub(in crate::template::parser) struct GuardParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for GuardParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Expression<'a>);
    type Output = Guard<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("if"),
            cut("Expected expression after `if`", expression(true)),
        )
    }

    #[inline]
    fn convert(
        &self,
        (if_tag, expression): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = if_tag
            .source()
            .clone()
            .merge(&expression.source(), "Expression expected after whitespace");

        Ok(Guard {
            if_tag: if_tag.source().clone(),
            expression,
            source,
        })
    }
}
