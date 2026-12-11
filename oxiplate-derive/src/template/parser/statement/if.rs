use super::helpers::pattern::Pattern;
use super::{Statement, StatementKind};
use crate::parser::Never;
use crate::template::parser::expression::{Expression, Keyword, KeywordParser, expression};
use crate::template::parser::prelude::*;
use crate::template::parser::template::Template;
use crate::template::parser::{Item, Res};

#[derive(Debug)]
pub(crate) enum IfType<'a> {
    If(Expression<'a>),
    IfLet(Pattern<'a>, Expression<'a>),
}

#[derive(Debug)]
pub(crate) struct If<'a> {
    pub ifs: Vec<(IfType<'a>, Template<'a>)>,
    pub otherwise: Option<Template<'a>>,
    pub is_ended: bool,
}

impl<'a> If<'a> {
    pub fn add_item(&mut self, item: Item<'a>) {
        if self.is_ended {
            internal_error!(
                item.source().span_token().unwrap(),
                "Attempted to add item to ended `if` statement",
            );
        }

        match item {
            Item::Statement(Statement {
                kind: StatementKind::ElseIf(ElseIf(if_type)),
                source,
            }) => {
                if let Some(ref mut ifs) = self.otherwise {
                    ifs.0.push(Item::CompileError {
                        message: "`else` previously present in this if statement; expected `endif`"
                            .to_string(),
                        error_source: source.clone(),
                        consumed_source: source,
                    });
                } else {
                    self.ifs.push((if_type, Template(vec![])));
                }
            }
            Item::Statement(Statement {
                kind: StatementKind::Else,
                source,
            }) => {
                if let Some(ref mut ifs) = self.otherwise {
                    ifs.0.push(Item::CompileError {
                        message: "`else` already present in this if statement; expected `endif`"
                            .to_string(),
                        error_source: source.clone(),
                        consumed_source: source,
                    });
                } else {
                    self.otherwise = Some(Template(vec![]));
                }
            }
            Item::Statement(Statement {
                kind: StatementKind::EndIf,
                source: _,
            }) => {
                self.is_ended = true;
            }
            Item::Statement(Statement { kind, source }) if !kind.expected_in_statements() => {
                if let Some(ref mut ifs) = self.otherwise {
                    ifs
                } else {
                    &mut self.ifs.last_mut().unwrap().1
                }
                .0
                .push(Item::CompileError {
                    message: "Unexpected statement in `if` statement; is an `endif` statement \
                              missing or `if` used instead of `elseif`?"
                        .to_string(),
                    error_source: source.clone(),
                    consumed_source: source,
                });
            }
            _ => {
                if let Some(template) = &mut self.otherwise {
                    template.0.push(item);
                } else {
                    self.ifs.last_mut().unwrap().1.0.push(item);
                }
            }
        }
    }
}

impl<'a> ToTokensWithMutState<'a> for If<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let mut tokens = TokenStream::new();
        let mut estimated_length = EstimatedLength::new(usize::MAX);

        let mut is_elseif = false;
        for (expression, template) in &self.ifs {
            state.local_variables.push_stack();

            match expression {
                IfType::If(expression) => {
                    let (expression, _expression_length) = expression.to_tokens_with_state(state);
                    let (template, template_length) = template.to_tokens_with_mut_state(state);
                    estimated_length = estimated_length.min(template_length);
                    if is_elseif {
                        tokens.append_all(quote! { else if #expression { #template } });
                    } else {
                        tokens.append_all(quote! { if #expression { #template } });
                    }
                }
                IfType::IfLet(pattern, expression) => {
                    let (expression, _expression_length) = expression.to_tokens_with_state(state);

                    state.local_variables.add(
                        pattern
                            .get_variables()
                            .iter()
                            .map(ToString::to_string)
                            .collect(),
                    );
                    let (template, template_length) = template.to_tokens_with_mut_state(state);
                    estimated_length = estimated_length.min(template_length);

                    let (pattern, _estimated_length) = pattern.to_tokens_with_state(state);

                    if is_elseif {
                        tokens.append_all(
                            quote! { else if let #pattern = #expression { #template } },
                        );
                    } else {
                        tokens.append_all(quote! { if let #pattern = #expression { #template } });
                    }
                }
            }

            state.local_variables.pop_stack();
            is_elseif = true;
        }
        if let Some(template) = &self.otherwise {
            state.local_variables.push_stack();

            let (template, template_length) = template.to_tokens_with_mut_state(state);
            estimated_length = estimated_length.min(template_length);
            tokens.append_all(quote! { else { #template } });

            state.local_variables.pop_stack();
        }

        (tokens, estimated_length)
    }
}

impl<'a> From<If<'a>> for StatementKind<'a> {
    fn from(statement: If<'a>) -> Self {
        StatementKind::If(statement)
    }
}

pub(in crate::template::parser) fn parse_if<'a>() -> IfParser<'a> {
    IfParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct IfParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for IfParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, (IfType<'a>, Source<'a>));
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("if"),
            cut("Expected an if expression", parse_if_generic()),
        )
    }

    #[inline]
    fn convert(
        &self,
        (keyword, (if_type, if_type_source)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = keyword
            .source()
            .clone()
            .merge(&if_type_source, "Type source expected after if");

        Ok(Statement {
            kind: If {
                ifs: vec![(if_type, Template(vec![]))],
                otherwise: None,
                is_ended: false,
            }
            .into(),
            source,
        })
    }
}

pub(in crate::template::parser) fn parse_if_generic<'a>() -> IfGenericParser<'a> {
    IfGenericParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct IfGenericParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for IfGenericParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = (IfType<'a>, Source<'a>);

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, keyword) =
            ignore_recoverable_errors(KeywordParser::new("let")).parse(tokens)?;

        if let Some(keyword) = keyword {
            let (tokens, (pattern, equal, expression)) = (
                cut(r#"Expected a pattern after "let""#, Pattern::parser()),
                cut("Expected `=`", take(TokenKind::Equal)),
                cut("Expected an expression after `=`", expression(true)),
            )
                .parse(tokens)?;

            let source = keyword
                .source()
                .clone()
                .merge(&pattern.source(), "Pattern expected after `let`")
                .merge(equal.source(), "`=` expected after pattern")
                .merge(&expression.source(), "Expression expected after `=`");

            Ok((tokens, (IfType::IfLet(pattern, expression), source)))
        } else {
            let (tokens, output) =
                cut("Expected an expression after `if`", expression(true)).parse(tokens)?;

            let source = output.source().clone();

            Ok((tokens, (IfType::If(output), source)))
        }
    }

    #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
            as Never<Self::TokenKind, Self::IntermediateOutput>
    }

    #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
    fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        unimplemented!("Parsing is fully handled by `Self::parse()`");
    }
}

pub(in crate::template::parser) fn parse_elseif<'a>() -> ElseIfParser<'a> {
    ElseIfParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ElseIfParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ElseIfParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, (IfType<'a>, Source<'a>));
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("elseif"),
            cut("Expected an if expression", parse_if_generic()),
        )
    }

    #[inline]
    fn convert(
        &self,
        (keyword, (if_type, if_source)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = keyword
            .source()
            .clone()
            .merge(&if_source, "Expression expected after `elseif`");

        Ok(Statement {
            kind: ElseIf(if_type).into(),
            source,
        })
    }
}

pub(in crate::template::parser) fn parse_else<'a>() -> ElseParser<'a> {
    ElseParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ElseParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ElseParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("else")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::Else,
            source: output.source().clone(),
        })
    }
}

pub(in crate::template::parser) fn parse_endif<'a>() -> EndIfParser<'a> {
    EndIfParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct EndIfParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for EndIfParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("endif")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::EndIf,
            source: output.source().clone(),
        })
    }
}

#[allow(clippy::module_name_repetitions)]
#[derive(Debug)]
pub(crate) struct ElseIf<'a>(IfType<'a>);

impl<'a> From<ElseIf<'a>> for StatementKind<'a> {
    fn from(statement: ElseIf<'a>) -> Self {
        StatementKind::ElseIf(statement)
    }
}
