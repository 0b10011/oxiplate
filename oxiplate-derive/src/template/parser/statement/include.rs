use std::collections::{HashMap, VecDeque};

use proc_macro2::{Ident, Literal};

use super::{Statement, StatementKind};
use crate::oxiplate_internal;
use crate::template::parser::expression::{Identifier, Keyword, KeywordParser, String};
use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct Include<'a> {
    path: String<'a>,
    block_from: Option<(Identifier<'a>, Keyword<'a>)>,
}

impl<'a> From<Include<'a>> for StatementKind<'a> {
    fn from(statement: Include<'a>) -> Self {
        StatementKind::Include(statement)
    }
}

impl<'a> ToTokensWithMutState<'a> for Include<'a> {
    fn to_tokens_with_mut_state<'b: 'a>(&'a self, state: &mut State<'b>) -> BuiltTokens {
        let mut tokens = TokenStream::new();

        let span = self.path.source().span_token();

        #[cfg(feature = "_oxiplate")]
        let oxiplate = quote_spanned! {span=> ::oxiplate::Oxiplate };
        #[cfg(not(feature = "_oxiplate"))]
        let oxiplate = quote_spanned! {span=> ::oxiplate_derive::Oxiplate };

        // Generate tokens for the included template.
        // They'll be injected into the main template later.
        //
        // `IncludingTemplate` doesn't include types for any fields
        // because the struct will be discarded
        // before type checks are done on the generated code.
        // The fields names need to be included
        // so the state can be properly built
        // and `foo` in a template
        // can be turned into `self.foo`
        // in the generated Rust code.
        let block_from = if !state.should_output() && state.block_to_output().is_some() {
            let block = state
                .block_to_output()
                .expect("Block was just checked for existence");
            let span = block.span();
            quote_spanned! {span=> oxiplate_hide_content from }
        } else if let Some((block, from)) = &self.block_from {
            quote! { #block #from }
        } else {
            quote! {}
        };
        let mut include_path = Literal::string(self.path.as_str());
        include_path.set_span(self.path.source().span_token());
        let fields = state.fields.iter().map(|field| Ident::new_raw(field, span));
        let template = quote_spanned! {span=>
            #[derive(#oxiplate)]
            #[oxiplate_include(#block_from #include_path)]
            struct IncludingTemplate {
                #(#fields: (),)*
            }
        };
        let (template, estimated_length, _block_to_output_status) =
            oxiplate_internal(template.into(), &VecDeque::from([&HashMap::new()]));

        let template: proc_macro2::TokenStream = template.into();

        tokens.append_all(quote! { #template });

        (tokens, estimated_length)
    }
}

pub(in crate::template::parser) fn parse_include<'a>() -> IncludeParser<'a> {
    IncludeParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct IncludeParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for IncludeParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        Keyword<'a>,
        Option<(Identifier<'a>, Keyword<'a>)>,
        String<'a>,
    );
    type Output = Statement<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            KeywordParser::new("include"),
            ignore_recoverable_errors((
                Identifier::parser(),
                cut(
                    "`from` expected after block name",
                    KeywordParser::new("from"),
                ),
            )),
            cut(
                r#"Expected path to template to include (e.g., `{% include "path/to/template.html.oxip" %}`)"#,
                String::parser(),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (include_keyword, block_from, path): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let mut source = include_keyword.source().clone();

        if let Some((block, from)) = &block_from {
            source = source
                .merge(block.source(), "Block name expected after `include`")
                .merge(from.source(), "`from` expected after block name");
        }

        source = source.merge(path.source(), "Path expected after `include`");

        Ok(Statement {
            kind: Include { path, block_from }.into(),
            source,
        })
    }
}
