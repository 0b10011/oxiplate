use std::collections::{HashMap, VecDeque};

use proc_macro2::Ident;
#[cfg(feature = "better-internal-errors")]
use syn::spanned::Spanned;

use super::{Statement, StatementKind};
use crate::state::Scope;
use crate::template::parser::Item;
use crate::template::parser::expression::{Identifier, Keyword, KeywordParser};
use crate::template::parser::prelude::*;
use crate::template::parser::template::Template;

#[derive(Debug)]
pub(crate) struct Block<'a> {
    pub(super) name: Identifier<'a>,
    pub(super) prefix: Template<'a>,
    parent_source: Option<Source<'a>>,
    pub(super) suffix: Option<Template<'a>>,
    pub(super) is_ended: bool,
}

impl<'a> Block<'a> {
    pub(crate) fn add_item(&mut self, item: Item<'a>) {
        if self.is_ended {
            internal_error!(
                item.source().span_token().unwrap(),
                "Attempted to add item to ended `block` statement",
            );
        }

        match item {
            Item::Statement(Statement {
                kind: StatementKind::EndBlock(Some(ended_block_name)),
                source,
            }) => {
                if self.name.as_str() == ended_block_name.as_str() {
                    self.is_ended = true;
                } else {
                    if let Some(ref mut suffix) = self.suffix {
                        suffix
                    } else {
                        &mut self.prefix
                    }
                    .0
                    .push(Item::CompileError {
                        message: format!(
                            "Expected to end block `{}`, but end tag for block `{}` found instead",
                            self.name.as_str(),
                            ended_block_name.as_str(),
                        ),
                        error_source: source.clone(),
                        consumed_source: source.clone(),
                    });
                }
            }
            Item::Statement(Statement {
                kind: StatementKind::EndBlock(None),
                ..
            }) => {
                self.is_ended = true;
            }
            Item::Statement(Statement {
                kind: StatementKind::Parent,
                source,
            }) => {
                if let Some(suffix) = &mut self.suffix {
                    suffix.0.push(Item::CompileError {
                        message: "Only one parent statement is allowed in a block statement"
                            .to_string(),
                        error_source: source.clone(),
                        consumed_source: source.clone(),
                    });
                } else {
                    self.parent_source = Some(source);
                    self.suffix = Some(Template(vec![]));
                }
            }
            Item::Statement(Statement { kind, source }) if !kind.expected_in_statements() => {
                if let Some(ref mut suffix) = self.suffix {
                    suffix
                } else {
                    &mut self.prefix
                }
                .0
                .push(Item::CompileError {
                    message: "Unexpected statement in `block` statement; is an `endblock` \
                              statement missing?"
                        .to_string(),
                    error_source: source.clone(),
                    consumed_source: source,
                });
            }
            _ => {
                if let Some(template) = &mut self.suffix {
                    template.0.push(item);
                } else {
                    self.prefix.0.push(item);
                }
            }
        }
    }

    fn build_block<'b: 'a>(
        &self,
        (child_prefix, child_prefix_length): BuiltTokens,
        (child_suffix, child_suffix_length): (Option<TokenStream>, EstimatedLength),
        mut block_stack: VecDeque<&HashMap<&str, (BuiltTokens, Option<BuiltTokens>)>>,
    ) -> BuiltTokens {
        let mut estimated_length = child_prefix_length + child_suffix_length;
        let mut tokens = TokenStream::new();

        #[cfg(feature = "_unreachable")]
        block_stack.clear();

        let Some(blocks) = block_stack.pop_front() else {
            internal_error!(
                child_prefix.span().unwrap(),
                "`build_block()` should not be called with an empty block stack",
            );
        };

        if let Some((prefix, suffix)) = blocks.get(self.name.as_str()) {
            let (prefix, prefix_length) = prefix;

            if let Some(child_suffix) = child_suffix {
                let (suffix, suffix_length) =
                    suffix
                        .as_ref()
                        .map_or((None, EstimatedLength::new(0)), |template| {
                            let (template, estimated_length) = template;
                            (Some(template), *estimated_length)
                        });

                if !block_stack.is_empty() {
                    return if suffix.is_some() {
                        self.build_block(
                            (
                                quote! { #child_prefix #prefix },
                                child_prefix_length + *prefix_length,
                            ),
                            (
                                Some(quote! { #suffix #child_suffix }),
                                suffix_length + child_suffix_length,
                            ),
                            block_stack,
                        )
                    } else {
                        self.build_block(
                            (
                                quote! { #child_prefix #prefix #child_suffix },
                                child_prefix_length + *prefix_length + child_suffix_length,
                            ),
                            (None, EstimatedLength::new(0)),
                            block_stack,
                        )
                    };
                }

                estimated_length += *prefix_length + suffix_length;
                tokens.append_all(quote! {
                    #child_prefix
                    #prefix
                    #suffix
                    #child_suffix
                });
            } else {
                tokens.append_all(child_prefix);
            }
        } else {
            if !block_stack.is_empty() && child_suffix.is_some() {
                return self.build_block(
                    (child_prefix, child_prefix_length),
                    (child_suffix, child_suffix_length),
                    block_stack,
                );
            }

            tokens.append_all(child_prefix);
            tokens.append_all(child_suffix);
        }
        (tokens, estimated_length)
    }
}

impl<'a> ToTokensWithMutState<'a> for Block<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        state.local_variables.push_stack();
        state.push_current_block(Ident::new(
            self.name.as_str(),
            self.name.source().span_token(),
        ));

        state.push_scope(Scope::Shared);
        let mut block_stack = state.blocks.clone();
        let block = HashMap::from([(
            self.name.as_str(),
            (
                self.prefix.to_tokens_with_mut_state(state),
                // Top-level blocks (i.e. not in an extends statement)
                // will never have a parent statement,
                // and therefore never have a suffix.
                self.suffix.as_ref().map(|_suffix| {
                    let span = self.parent_source.as_ref().expect("Parent source should be set when suffix is").span_token();
                    (quote_spanned! {span=> compile_error!("`parent` statement not expected in top-level block. It is only allowed in `block` statements that are in `extends` statements."); }, EstimatedLength::new(0))
                }),
            ),
        )]);
        block_stack.push_back(&block);

        let tokens = self.build_block(
            (quote! {}, EstimatedLength::new(0)),
            (Some(quote! {}), EstimatedLength::new(0)),
            block_stack,
        );

        state.pop_current_block();
        state.pop_scope();
        state.local_variables.pop_stack();

        tokens
    }
}

impl<'a> From<Block<'a>> for StatementKind<'a> {
    fn from(statement: Block<'a>) -> Self {
        StatementKind::Block(statement)
    }
}

pub(in crate::template::parser) fn parse_block<'a>() -> BlockParser<'a> {
    BlockParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct BlockParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for BlockParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Identifier<'a>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("block"),
            cut(
                "Expected a block name (e.g., `{% block content %}`)",
                Identifier::parser(),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (block_keyword, name): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = block_keyword
            .source()
            .clone()
            .merge(name.source(), "Block name expected after whitespace");

        Ok(Statement {
            kind: Block {
                name,
                prefix: Template(vec![]),
                parent_source: None,
                suffix: None,
                is_ended: false,
            }
            .into(),
            source,
        })
    }
}

pub(in crate::template::parser) fn parse_parent<'a>() -> ParentParser<'a> {
    ParentParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ParentParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for ParentParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Keyword<'a>;
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        KeywordParser::new("parent")
    }

    #[inline]
    fn convert(&self, output: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Statement {
            kind: StatementKind::Parent,
            source: output.source().clone(),
        })
    }
}

pub(in crate::template::parser) fn parse_endblock<'a>() -> EndBlockParser<'a> {
    EndBlockParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct EndBlockParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for EndBlockParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, Option<Identifier<'a>>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("endblock"),
            ignore_recoverable_errors(Identifier::parser()),
        )
    }

    #[inline]
    fn convert(
        &self,
        (keyword, block_name): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let source = keyword.source().to_owned().merge_some(
            block_name.as_ref().map(Identifier::source),
            "Block name expected after `endblock`",
        );

        Ok(Statement {
            kind: StatementKind::EndBlock(block_name),
            source,
        })
    }
}
