use std::collections::HashSet;

use super::helpers::pattern::Pattern;
use super::{State, Statement, StatementKind};
use crate::template::parser::Item;
use crate::template::parser::expression::{Expression, Keyword, KeywordParser, expression};
use crate::template::parser::prelude::*;
use crate::template::parser::template::Template;

#[derive(Debug)]
pub(crate) struct For<'a> {
    #[allow(clippy::struct_field_names)]
    for_keyword: Keyword<'a>,
    pattern: Pattern<'a>,
    in_keyword: Keyword<'a>,
    expression: Expression<'a>,
    template: Template<'a>,
    otherwise: Option<Template<'a>>,
    pub(super) is_ended: bool,
}

impl<'a> For<'a> {
    pub(crate) fn add_item(&mut self, item: Item<'a>) {
        if self.is_ended {
            internal_error!(
                item.source().span_token().unwrap(),
                "Attempted to add item to ended `for` statement",
            );
        }

        match item {
            Item::Statement(Statement {
                kind: StatementKind::Else,
                source,
            }) => {
                if let Some(ref mut ifs) = self.otherwise {
                    ifs.0.push(Item::CompileError {
                        message: "`else` previously present in this `for` statement; expected \
                                  `endfor`"
                            .to_string(),
                        error_source: source.clone(),
                        consumed_source: source,
                    });
                } else {
                    self.otherwise = Some(Template(vec![]));
                }
            }
            Item::Statement(Statement {
                kind: StatementKind::EndFor,
                ..
            }) => {
                self.is_ended = true;
            }
            Item::Statement(Statement { kind, source }) if !kind.expected_in_statements() => {
                if let Some(ref mut template) = self.otherwise {
                    template
                } else {
                    &mut self.template
                }
                .0
                .push(Item::CompileError {
                    message: "Unexpected statement in `for` statement; is an `endfor` statement \
                              missing?"
                        .to_string(),
                    error_source: source.clone(),
                    consumed_source: source,
                });
            }
            _ => {
                if let Some(otherwise) = &mut self.otherwise {
                    otherwise.0.push(item);
                } else {
                    self.template.0.push(item);
                }
            }
        }
    }

    pub(crate) fn get_active_variables(&'a self) -> HashSet<&'a str> {
        self.pattern.get_variables()
    }
}

impl<'a> ToTokensWithMutState<'a> for For<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let mut tokens = TokenStream::new();
        let mut estimated_length = EstimatedLength::new(0);

        let For {
            for_keyword,
            pattern,
            in_keyword,
            expression,
            template,
            otherwise,
            is_ended: _,
        } = self;

        let (expression, _expression_length) = expression.to_tokens_with_state(state);

        state.local_variables.push_stack();

        state.local_variables.add(
            self.get_active_variables()
                .iter()
                .map(ToString::to_string)
                .collect(),
        );
        let (template, template_length) = template.to_tokens_with_mut_state(state);

        // Loops will very likely run at least twice.
        estimated_length += template_length * 2;

        let (pattern, _estimated_length) = pattern.to_tokens_with_state(state);
        if let Some(otherwise) = otherwise {
            let (otherwise, otherwise_length) = otherwise.to_tokens_with_mut_state(state);
            estimated_length = estimated_length.min(otherwise_length);
            tokens.append_all(quote! {
                {
                    let mut oxiplate_loop_had_item = false;
                    #for_keyword #pattern #in_keyword #expression {
                        oxiplate_loop_had_item = true;
                        #template
                    }
                    if !oxiplate_loop_had_item {
                        #otherwise
                    }
                }
            });
        } else {
            tokens
                .append_all(quote! { #for_keyword #pattern #in_keyword #expression { #template } });
        }

        state.local_variables.pop_stack();

        (tokens, estimated_length)
    }
}

impl<'a> From<For<'a>> for StatementKind<'a> {
    fn from(statement: For<'a>) -> Self {
        StatementKind::For(statement)
    }
}

pub(in crate::template::parser) fn parse_for<'a>() -> ForParser<'a> {
    ForParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ForParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ForParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Pattern<'a>, Keyword<'a>, Expression<'a>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("for"),
            cut("Expected a pattern", Pattern::parser()),
            cut("Expected 'in'", KeywordParser::new("in")),
            cut("Expected an expression after `in`", expression(true)),
        )
    }

    #[inline]
    fn convert(
        &self,
        (for_keyword, pattern, in_keyword, expression): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = for_keyword
            .source()
            .clone()
            .merge(&pattern.source(), "Ident expected after whitespace")
            .merge(in_keyword.source(), "`in` expected after whitespace")
            .merge(&expression.source(), "Expression expected after whitespace");

        Ok(Statement {
            kind: For {
                for_keyword,
                pattern,
                in_keyword,
                expression,
                template: Template(vec![]),
                otherwise: None,
                is_ended: false,
            }
            .into(),
            source,
        })
    }
}

pub(in crate::template::parser) fn parse_endfor<'a>() -> EndForParser<'a> {
    EndForParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct EndForParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for EndForParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("endfor")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::EndFor,
            source: output.source().clone(),
        })
    }
}

#[derive(Debug)]
pub(crate) struct Break<'a>(Keyword<'a>);

impl<'a> Break<'a> {
    pub(in crate::template::parser) fn parser() -> BreakParser<'a> {
        BreakParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        self.0.source()
    }
}

impl<'a> ToTokensWithMutState<'a> for Break<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, _state: &mut State<'b>) -> BuiltTokens {
        let span = self.0.source().span_token();
        let keyword = &self.0;

        (quote_spanned! {span=> #keyword; }, EstimatedLength::new(0))
    }
}

impl<'a> From<Keyword<'a>> for Break<'a> {
    fn from(value: Keyword<'a>) -> Self {
        Break(value)
    }
}

impl<'a> From<Break<'a>> for Statement<'a> {
    fn from(value: Break<'a>) -> Self {
        Statement {
            source: value.source().clone(),
            kind: StatementKind::Break(value),
        }
    }
}

pub(in crate::template::parser) struct BreakParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for BreakParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Self::Output;
    type Output = Break<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        into(KeywordParser::new("break"))
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(value)
    }
}

#[derive(Debug)]
pub(crate) struct Continue<'a>(Keyword<'a>);

impl<'a> Continue<'a> {
    pub(in crate::template::parser) fn parser() -> ContinueParser<'a> {
        ContinueParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        self.0.source()
    }
}

impl<'a> ToTokensWithMutState<'a> for Continue<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, _state: &mut State<'b>) -> BuiltTokens {
        let span = self.0.source().span_token();
        let keyword = &self.0;

        (quote_spanned! {span=> #keyword; }, EstimatedLength::new(0))
    }
}

impl<'a> From<Keyword<'a>> for Continue<'a> {
    fn from(value: Keyword<'a>) -> Self {
        Continue(value)
    }
}

impl<'a> From<Continue<'a>> for Statement<'a> {
    fn from(value: Continue<'a>) -> Self {
        Statement {
            source: value.source().clone(),
            kind: StatementKind::Continue(value),
        }
    }
}

pub(in crate::template::parser) struct ContinueParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ContinueParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Self::Output;
    type Output = Continue<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        into(KeywordParser::new("continue"))
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(value)
    }
}
