use std::collections::HashMap;

use proc_macro2::{Ident, Literal};

use super::{Statement, StatementKind, StaticType};
use crate::state::Scope;
use crate::template::parser::Item;
use crate::template::parser::expression::{Keyword, KeywordParser, String};
use crate::template::parser::prelude::*;
use crate::template::parser::template::Template;

#[derive(Debug)]
pub(crate) struct Extends<'a> {
    #[expect(
        clippy::box_collection,
        reason = "Reduces `blocks` from 48 bytes to 8 and keeps `Item` under 128 bytes"
    )]
    blocks: Box<HashMap<&'a str, (Template<'a>, Option<Template<'a>>)>>,
    path: String<'a>,
    template: Template<'a>,
}

impl<'a> Extends<'a> {
    pub(crate) fn add_item(&mut self, item: Item<'a>) {
        #[allow(clippy::match_same_arms)]
        match item {
            // Comments are fine to keep
            Item::Comment(_) => self.template.0.push(item),

            // Compile errors must be kept
            Item::CompileError { .. } => self.template.0.push(item),

            // Whitespace should be ignored
            Item::Whitespace(_) => (),
            Item::Static(_, StaticType::Whitespace) => (),

            // Block statements are allowed, but other statements should fail
            Item::Statement(Statement {
                kind: StatementKind::Block(block),
                ..
            }) => {
                self.blocks.insert(
                    block.name.as_str(),
                    (block.prefix, block.suffix.map(|suffix| *suffix)),
                );
            }
            Item::Statement(statement) => self.template.0.push(Item::CompileError {
                message: "Only block statements are allowed here, along with comments and \
                          whitespace."
                    .to_owned(),
                error_source: statement.source.clone(),
                consumed_source: statement.source.clone(),
            }),

            // No static text or writs allowed
            Item::Static(text, StaticType::Text) => {
                self.template.0.push(Item::CompileError {
                    message: "Text is not allowed here. Only comments, whitespace, and block \
                              statements are allowed."
                        .to_owned(),
                    error_source: text.1.clone(),
                    consumed_source: text.1.clone(),
                });
            }
            Item::Writ(writ) => {
                self.template.0.push(Item::CompileError {
                    message: "Writs are not allowed here. Only comments, whitespace, and block \
                              statements are allowed."
                        .to_owned(),
                    error_source: writ.source().clone(),
                    consumed_source: writ.source().clone(),
                });
            }
        }
    }
}

impl<'a> ToTokensWithMutState<'a> for Extends<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let span = self.path.source().span_token();
        let mut path = Literal::string(self.path.as_str());
        path.set_span(span);

        #[cfg(feature = "_oxiplate")]
        let oxiplate = quote_spanned! {span=> ::oxiplate::Oxiplate };
        #[cfg(not(feature = "_oxiplate"))]
        let oxiplate = quote_spanned! {span=> ::oxiplate_derive::Oxiplate };

        let (template, _template_length) = &self.template.to_tokens_with_mut_state(state);
        let mut tokens: TokenStream = quote! { #template };

        // `Template` doesn't include types for any fields
        // because the struct will be discarded
        // before type checks are done on the generated code.
        // The fields names need to be included
        // so the state can be properly built
        // and `foo` in a template
        // can be turned into `self.foo`
        // in the generated Rust code.
        let block_from = if let Some(block) = state.block_to_output() {
            let span = block.span();
            quote_spanned! {span=> #block from }
        } else {
            quote! {}
        };
        let fields = state.fields.iter().map(|field| Ident::new_raw(field, span));
        let template_to_extend = quote_spanned! {span=>
            #[derive(#oxiplate)]
            #[oxiplate_extends(#block_from #path)]
            struct Template {
                #(#fields: (),)*
            }
        };

        let mut block_stack = state.blocks.clone();
        let mut blocks = HashMap::new();
        for (name, block) in self.blocks.as_ref() {
            state.push_current_block(Ident::new(name, self.path.source().span_token()));

            state.push_scope(Scope::Shared);
            state.local_variables.push_stack();
            let prefix = block.0.to_tokens_with_mut_state(state);
            state.local_variables.pop_stack();
            state.pop_scope();

            let suffix = if block.1.is_none() {
                None
            } else {
                state.push_scope(Scope::Shared);

                state.local_variables.push_stack();

                let suffix = block
                    .1
                    .as_ref()
                    .map(|suffix| suffix.to_tokens_with_mut_state(state));

                state.local_variables.pop_stack();

                state.pop_scope();

                suffix
            };

            state.pop_current_block();
            blocks.insert(*name, (prefix, suffix));
        }
        block_stack.push_back(&blocks);

        let (template, estimated_length, block_to_output_status) =
            crate::oxiplate_internal(template_to_extend.into(), &block_stack);

        state.merge_block_to_output_status(block_to_output_status);

        let template: TokenStream = template.into();

        tokens.append_all(quote! {
            #template
        });
        (tokens, estimated_length)
    }
}

impl<'a> From<Extends<'a>> for StatementKind<'a> {
    fn from(statement: Extends<'a>) -> Self {
        StatementKind::Extends(statement)
    }
}

pub(in crate::template::parser) fn parse_extends<'a>() -> ExtendsParser<'a> {
    ExtendsParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct ExtendsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> BasicParser<'a> for ExtendsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Keyword<'a>, String<'a>);
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("extends"),
            cut(
                r#"Expected path to template to extend (e.g., `{% extends "path/to/template.html.oxip" %}`)"#,
                String::parser(),
            ),
        )
    }

    #[inline]
    fn convert(&self, (extends_keyword, path): Self::IntermediateOutput) -> Self::Output {
        let source = extends_keyword
            .source()
            .clone()
            .merge(path.source(), "Path expected after `\"`");

        Statement {
            kind: Extends {
                blocks: Box::new(HashMap::new()),
                path,
                template: Template(vec![]),
            }
            .into(),
            source,
        }
    }
}
