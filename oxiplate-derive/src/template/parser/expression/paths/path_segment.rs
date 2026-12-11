use super::GenericArgs;
use crate::template::parser::expression::path::PathIdentSegment;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-TypePathSegment>
#[derive(Debug)]
pub(crate) struct TypePathSegment<'a> {
    ident_segment: PathIdentSegment<'a>,

    /// `Source` is optional path separator (`::`).
    generics: Option<(Option<Source<'a>>, Box<GenericArgs<'a>>)>,
}

impl<'a> TypePathSegment<'a> {
    /// Helper function to build a type path segment for a test.
    #[cfg(test)]
    pub(crate) fn new_for_test(
        ident_segment: PathIdentSegment<'a>,
        generics: Option<(Option<Source<'a>>, Box<GenericArgs<'a>>)>,
    ) -> Self {
        Self {
            ident_segment,
            generics,
        }
    }

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-TypePathSegment>
    pub(in crate::template::parser) fn parser() -> TypePathSegmentParser<'a> {
        TypePathSegmentParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> Source<'a> {
        let mut source = self.ident_segment.source().clone();

        if let Some((separator, generics)) = &self.generics {
            source = source
                .merge_some(separator.as_ref(), "`::` expected after ident segment")
                .merge(
                    &generics.source(),
                    "Generics expected after ident segment or `::`",
                );
        }

        source
    }
}

impl<'a> ToTokensWithState<'a> for TypePathSegment<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut tokens = TokenStream::new();

        self.ident_segment.to_tokens(&mut tokens);

        if let Some((separator, generics)) = &self.generics {
            if let Some(separator) = separator {
                let span = separator.span_token();
                tokens.append_all(quote_spanned! {span=> :: });
            }

            tokens.append_all(generics.to_tokens_with_state(state).0);
        }

        (tokens, EstimatedLength::new(0))
    }
}

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-TypePathSegment>
pub(in crate::template::parser) struct TypePathSegmentParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TypePathSegmentParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        PathIdentSegment<'a>,
        Option<(Option<&'a Token<'a>>, GenericArgs<'a>)>,
    );
    type Output = TypePathSegment<'a>;

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-TypePathSegment>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            PathIdentSegment::parser(),
            ignore_recoverable_errors((
                ignore_recoverable_errors(take(TokenKind::PathSeparator)),
                GenericArgs::parser(),
            )),
        )
    }

    #[inline]
    fn convert(
        &self,
        (ident_segment, generics): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let generics = generics.map(|(separator, generics)| {
            let separator = separator.map(|separator| separator.source().clone());
            let generics = Box::new(generics);

            (separator, generics)
        });

        Ok(TypePathSegment {
            ident_segment,
            generics,
        })
    }
}
