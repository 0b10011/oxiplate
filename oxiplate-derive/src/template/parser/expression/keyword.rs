use proc_macro2::Ident;

use super::Identifier;
use crate::parser::Never;
use crate::template::parser::prelude::*;

#[derive(Debug)]
pub(crate) struct Keyword<'a> {
    source: &'a Source<'a>,
}

impl<'a> Keyword<'a> {
    pub fn source(&self) -> &Source<'a> {
        self.source
    }
}

impl ToTokens for Keyword<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let span = self.source.span_token();
        let keyword = Ident::new(self.source.as_str(), span);
        tokens.append_all(quote_spanned! {span=> #keyword });
    }
}

impl<'a> From<Keyword<'a>> for Source<'a> {
    fn from(value: Keyword<'a>) -> Self {
        value.source().clone()
    }
}

pub(in crate::template::parser) struct KeywordParser {
    keyword: &'static str,
}

impl KeywordParser {
    pub fn new(keyword: &'static str) -> Self {
        Self { keyword }
    }
}

impl<'a> Parser<'a> for KeywordParser {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Keyword<'a>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, ident) = Identifier::parser().parse(tokens)?;

        if ident.as_str() != self.keyword {
            return Err(Error::Recoverable {
                message: format!(
                    "Identifier `{}` did not match expected keyword `{}`",
                    ident.as_str(),
                    self.keyword
                ),
                source: ident.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        }

        Ok((
            tokens,
            Keyword {
                source: ident.source(),
            },
        ))
    }

    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
            as Never<Self::TokenKind, Self::IntermediateOutput>
    }

    fn convert(&self, _value: Self::IntermediateOutput) -> Self::Output {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
    }
}
