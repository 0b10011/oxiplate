pub(in crate::template::parser) mod r#const;
pub(in crate::template::parser) mod lifetime;
pub(in crate::template::parser) mod r#type;

use self::r#const::ConstParam;
use self::lifetime::LifetimeParam;
use self::r#type::TypeParam;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
#[derive(Debug)]
pub(in crate::template::parser) struct GenericParams<'a> {
    /// `Source` is the comma (`,`)
    first_generics: Vec<(GenericParam<'a>, Source<'a>)>,

    /// `Source` is the comma (`,`)
    last_generic: Option<(GenericParam<'a>, Option<Source<'a>>)>,

    /// `Source` is the full list including wrapping `<` and `>`
    source: Source<'a>,
}

impl<'a> GenericParams<'a> {
    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
    pub(in crate::template::parser) fn parser() -> GenericParamsParser<'a> {
        GenericParamsParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn source(&self) -> &Source<'a> {
        &self.source
    }
}

impl<'a> ToTokensWithState<'a> for GenericParams<'a> {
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

/// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
pub(in crate::template::parser) struct GenericParamsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for GenericParamsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        &'a Token<'a>,
        (
            Vec<(GenericParam<'a>, &'a Token<'a>)>,
            Option<(GenericParam<'a>, Option<&'a Token<'a>>)>,
        ),
        &'a Token<'a>,
    );
    type Output = GenericParams<'a>;

    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            take(TokenKind::LessThan),
            (
                many0((GenericParam::parser(), take(TokenKind::Comma))),
                ignore_recoverable_errors((
                    GenericParam::parser(),
                    ignore_recoverable_errors(take(TokenKind::Comma)),
                )),
            ),
            cut(
                "Expected `>` to end generic params",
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

        Ok(GenericParams {
            first_generics: first_generics
                .into_iter()
                .map(|(generic, comma)| (generic, comma.source().clone()))
                .collect(),
            last_generic,
            source,
        })
    }
}

/// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParam>
#[derive(Debug)]
pub(in crate::template::parser) enum GenericParam<'a> {
    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-LifetimeParam>
    Lifetime(LifetimeParam<'a>),

    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-TypeParam>
    Type(TypeParam<'a>),

    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-ConstParam>
    Const(ConstParam<'a>),
}

impl<'a> GenericParam<'a> {
    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
    pub(in crate::template::parser) fn parser() -> GenericParamParser<'a> {
        GenericParamParser {
            phantom_data: PhantomData,
        }
    }

    pub(super) fn source(&self) -> Source<'a> {
        match self {
            Self::Lifetime(lifetime) => lifetime.source(),
            Self::Type(type_param) => type_param.source().clone(),
            Self::Const(constant) => constant.source().clone(),
        }
    }
}

impl<'a> ToTokensWithState<'a> for GenericParam<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        match self {
            Self::Lifetime(lifetime) => lifetime.to_tokens_with_state(state),
            Self::Type(type_param) => type_param.to_tokens_with_state(state),
            Self::Const(constant) => constant.to_tokens_with_state(state),
        }
    }
}

/// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
pub(in crate::template::parser) struct GenericParamParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for GenericParamParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Self::Output;
    type Output = GenericParam<'a>;

    /// See: <https://doc.rust-lang.org/reference/items/generics.html#railroad-GenericParams>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        alt((
            into(LifetimeParam::parser()),
            into(ConstParam::parser()),
            into(TypeParam::parser()),
        ))
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(value)
    }
}
