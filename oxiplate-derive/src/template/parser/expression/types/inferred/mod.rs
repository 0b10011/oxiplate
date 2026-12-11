use super::no_bounds::TypeNoBounds;
use crate::template::parser::expression::KeywordParser;
use crate::template::parser::prelude::*;

/// See: <https://doc.rust-lang.org/reference/types/inferred.html#railroad-InferredType>
#[derive(Debug)]
pub(crate) struct InferredType<'a> {
    source: Source<'a>,
}

impl<'a> InferredType<'a> {
    /// See: <https://doc.rust-lang.org/reference/types/inferred.html#railroad-InferredType>
    pub(in crate::template::parser) fn parser() -> InferredTypeParser<'a> {
        InferredTypeParser {
            phantom_data: PhantomData,
        }
    }

    pub(crate) fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for InferredType<'a> {
    fn to_tokens_with_state(&self, _state: &State<'a>) -> BuiltTokens {
        let span = self.source.span_token();

        (quote_spanned! {span=> _ }, EstimatedLength::new(0))
    }
}

impl<'a> From<InferredType<'a>> for TypeNoBounds<'a> {
    fn from(value: InferredType<'a>) -> Self {
        TypeNoBounds::Inferred(value)
    }
}

/// See: <https://doc.rust-lang.org/reference/types/inferred.html#railroad-InferredType>
pub(in crate::template::parser) struct InferredTypeParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for InferredTypeParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = TODO;
    type Output = InferredType<'a>;

    /// See: <https://doc.rust-lang.org/reference/types/inferred.html#railroad-InferredType>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let (tokens, underscore) = KeywordParser::new("_").parse(tokens)?;

        Ok((
            tokens,
            InferredType {
                source: underscore.source().to_owned(),
            },
        ))
    }
}
