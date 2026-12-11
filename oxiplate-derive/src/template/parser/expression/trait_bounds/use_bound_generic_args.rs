use super::lifetime::Lifetime;
use crate::parser::Never;
use crate::template::parser::expression::Identifier;
use crate::template::parser::expression::path::SelfCurrentType;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-UseBoundGenericArgs>
#[derive(Debug)]
pub(in crate::template::parser) struct UseBoundGenericArgs<'a> {
    first_generics: Vec<(UseBoundGenericArg<'a>, Source<'a>)>,
    last_generic: Option<(UseBoundGenericArg<'a>, Option<Source<'a>>)>,

    /// Full source, including wrapping `<` and `>`.
    source: Source<'a>,
}

impl<'a> UseBoundGenericArgs<'a> {
    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-UseBoundGenericArgs>
    pub(in crate::template::parser) fn parser() -> UseBoundGenericArgsParser<'a> {
        UseBoundGenericArgsParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for UseBoundGenericArgs<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut inner_tokens = TokenStream::new();

        for (arg, comma) in &self.first_generics {
            let span = comma.span_token();
            let arg = arg.to_tokens_with_state(state).0;
            inner_tokens.append_all(quote_spanned! {span=> #arg, });
        }

        if let Some((generic, comma)) = &self.last_generic {
            inner_tokens.append_all(generic.to_tokens_with_state(state).0);
            if let Some(comma) = comma {
                let span = comma.span_token();
                inner_tokens.append_all(quote_spanned! {span=> , });
            }
        }

        let span = self.source.span_token();
        (
            quote_spanned! {span=> <#inner_tokens> },
            EstimatedLength::new(0),
        )
    }
}

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-UseBoundGenericArgs>
pub(in crate::template::parser) struct UseBoundGenericArgsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for UseBoundGenericArgsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        (
            Vec<(UseBoundGenericArg<'a>, &'a Token<'a>)>,
            Option<(UseBoundGenericArg<'a>, Option<&'a Token<'a>>)>,
        ),
        &'a Token<'a>,
    );
    type Output = UseBoundGenericArgs<'a>;

    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-UseBoundGenericArgs>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::LessThan),
            (
                many0((UseBoundGenericArg::parser(), take(TokenKind::Comma))),
                ignore_recoverable_errors((
                    UseBoundGenericArg::parser(),
                    ignore_recoverable_errors(take(TokenKind::Comma)),
                )),
            ),
            cut(
                "Expected `>` to end use bound generic args",
                take(TokenKind::GreaterThan),
            ),
        )
    }

    #[inline]
    fn convert(
        &self,
        (less_than, (mut first_generics, last_generic), greater_than): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let last_generic = if last_generic.is_some() {
            last_generic
                .map(|(generic, comma)| (generic, comma.map(|comma| comma.source().clone())))
        } else {
            first_generics
                .pop()
                .map(|(generic, comma)| (generic, Some(comma.source().clone())))
        };

        let mut source = less_than.source().clone();

        for (generic, comma) in &first_generics {
            source = source
                .merge(&generic.source(), "Generic expected after `,` or `<`")
                .merge(comma.source(), "`,` expected after generic");
        }

        if let Some((generic, comma)) = &last_generic {
            source = source
                .merge(&generic.source(), "Generic expected after `,` or `<`")
                .merge_some(comma.as_ref(), "`,` expected after last generic");
        }

        source = source.merge(greater_than.source(), "`>` expected after generics");

        Ok(UseBoundGenericArgs {
            first_generics: first_generics
                .into_iter()
                .map(|(generic, comma)| (generic, comma.source().clone()))
                .collect(),
            last_generic,
            source,
        })
    }
}

/// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-UseBoundGenericArg>
#[derive(Debug)]
pub(in crate::template::parser) enum UseBoundGenericArg<'a> {
    /// See: <https://doc.rust-lang.org/reference/trait-bounds.html#railroad-Lifetime>
    Lifetime(Lifetime<'a>),

    /// See: <https://doc.rust-lang.org/reference/identifiers.html#railroad-IDENTIFIER>
    Identifier(Identifier<'a>),

    /// `Self`
    SelfKeyword(SelfCurrentType<'a>),
}

impl<'a> UseBoundGenericArg<'a> {
    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-GenericArg>
    pub(in crate::template::parser) fn parser() -> UseBoundGenericArgParser<'a> {
        UseBoundGenericArgParser {
            phantom_data: PhantomData,
        }
    }

    pub(super) fn source(&self) -> Source<'a> {
        match self {
            Self::Lifetime(lifetime) => lifetime.source().clone(),
            Self::Identifier(identifier) => identifier.source().clone(),
            Self::SelfKeyword(keyword) => keyword.source().to_owned(),
        }
    }
}

impl<'a> ToTokensWithState<'a> for UseBoundGenericArg<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        match self {
            Self::Lifetime(lifetime) => lifetime.to_tokens_with_state(state),
            Self::Identifier(identifier) => (identifier.to_token_stream(), EstimatedLength::new(0)),
            Self::SelfKeyword(keyword) => keyword.to_tokens_with_state(state),
        }
    }
}

impl<'a> From<Identifier<'a>> for UseBoundGenericArg<'a> {
    fn from(value: Identifier<'a>) -> Self {
        Self::Identifier(value)
    }
}

impl<'a> From<Lifetime<'a>> for UseBoundGenericArg<'a> {
    fn from(value: Lifetime<'a>) -> Self {
        Self::Lifetime(value)
    }
}

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-GenericArg>
pub(in crate::template::parser) struct UseBoundGenericArgParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for UseBoundGenericArgParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = UseBoundGenericArg<'a>;

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-GenericArg>
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, keyword) =
            ignore_recoverable_errors(SelfCurrentType::parser()).parse(tokens)?;

        if let Some(keyword) = keyword {
            return Ok((tokens, UseBoundGenericArg::SelfKeyword(keyword)));
        }

        alt((into(Lifetime::parser()), into(Identifier::parser()))).parse(tokens)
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
