use proc_macro2::Ident;

use super::Expression;
use super::paths::GenericArgs;
use crate::parser::Never;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::Token;

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathExprSegment>
#[derive(Debug)]
pub(in crate::template::parser) struct PathExprSegment<'a> {
    ident_segment: PathIdentSegment<'a>,
    generics: Option<(Separator<'a>, GenericArgs<'a>)>,
}

impl<'a> PathExprSegment<'a> {
    pub(in crate::template::parser) fn new(
        ident_segment: PathIdentSegment<'a>,
        generics: Option<(Separator<'a>, GenericArgs<'a>)>,
    ) -> Self {
        Self {
            ident_segment,
            generics,
        }
    }

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathExprSegment>
    pub(in crate::template::parser) fn parser() -> PathExprSegmentParser<'a> {
        PathExprSegmentParser {
            phantom_data: PhantomData,
        }
    }

    pub fn source(&self) -> Source<'a> {
        let mut source = self.ident_segment.source().clone();

        if let Some((separator, generics)) = &self.generics {
            source = source
                .merge(&separator.0, "`::` expected after ident segment")
                .merge(&generics.source(), "Generics expected after `::`");
        }

        source
    }
}

impl<'a> ToTokensWithState<'a> for PathExprSegment<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let mut tokens = TokenStream::new();
        self.ident_segment.to_tokens(&mut tokens);
        if let Some((separator, generics)) = &self.generics {
            let span = separator.source().span_token();
            tokens.append_all(quote_spanned! {span=> :: });
            tokens.append_all(generics.to_tokens_with_state(state).0);
        }

        (tokens, EstimatedLength::new(0))
    }
}

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathExprSegment>
pub(in crate::template::parser) struct PathExprSegmentParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PathExprSegmentParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        PathIdentSegment<'a>,
        Option<(&'a Token<'a>, GenericArgs<'a>)>,
    );
    type Output = PathExprSegment<'a>;

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathExprSegment>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            PathIdentSegment::parser(),
            ignore_recoverable_errors((take(TokenKind::PathSeparator), GenericArgs::parser())),
        )
    }

    #[inline]
    fn convert(
        &self,
        (ident_segment, generics): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let generics = generics.map(|(separator, generics)| {
            let separator = Separator(separator.source().clone());
            (separator, generics)
        });

        Ok(PathExprSegment {
            ident_segment,
            generics,
        })
    }
}

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathIdentSegment>
#[derive(Debug)]
pub(in crate::template::parser) enum PathIdentSegment<'a> {
    Identifier(Identifier<'a>),

    /// `Self`, `self`, `super`, `crate`
    Keyword(Source<'a>),

    /// `oxiplate_template_string`,
    /// but the `Source` is only for the span
    /// and will not actually be that value.
    TemplateString(Source<'a>),
}

impl<'a> PathIdentSegment<'a> {
    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathIdentSegment>
    pub(in crate::template::parser) fn parser() -> PathIdentSegmentParser<'a> {
        PathIdentSegmentParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn source(&self) -> &Source<'a> {
        match self {
            Self::Identifier(identifier) => identifier.source(),
            Self::Keyword(source) | Self::TemplateString(source) => source,
        }
    }
}

impl ToTokens for PathIdentSegment<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            Self::Identifier(identifier) => identifier.to_tokens(tokens),
            Self::Keyword(source) => {
                let identifier = Ident::new(source.as_str(), source.span_token());
                identifier.to_tokens(tokens);
            }
            Self::TemplateString(source) => {
                let identifier = Ident::new("oxiplate_template_string", source.span_token());
                identifier.to_tokens(tokens);
            }
        }
    }
}

/// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathIdentSegment>
pub(in crate::template::parser) struct PathIdentSegmentParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PathIdentSegmentParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = &'a Token<'a>;
    type Output = PathIdentSegment<'a>;

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathIdentSegment>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        alt((
            take(TokenKind::Ident),
            take(TokenKind::SelfCurrentModule),
            take(TokenKind::SelfCurrentType),
            take(TokenKind::Super),
            take(TokenKind::Crate),
        ))
    }

    #[inline]
    fn convert(&self, ident_segment: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        let ident_segment = match ident_segment.kind() {
            TokenKind::Ident => PathIdentSegment::Identifier(Identifier {
                source: ident_segment.source(),
            }),
            _ => PathIdentSegment::Keyword(ident_segment.source().clone()),
        };

        Ok(ident_segment)
    }
}

/// See: <https://doc.rust-lang.org/reference/identifiers.html#railroad-IDENTIFIER>
#[derive(Debug)]
pub(in crate::template::parser) struct Identifier<'a> {
    source: &'a Source<'a>,
}

impl<'a> Identifier<'a> {
    /// Helper function to build a type path for a test.
    #[cfg(test)]
    pub(crate) fn new_for_test(source: &'a Source<'a>) -> Self {
        Self { source }
    }

    /// See: <https://doc.rust-lang.org/reference/identifiers.html#railroad-IDENTIFIER>
    pub(in crate::template::parser) fn parser() -> IdentifierParser<'a> {
        IdentifierParser {
            phantom_data: PhantomData,
        }
    }

    /// Parses an identifier while returning an error for reserved keywords.
    /// Reserved keywords apply specifically to keywords
    /// that are parsed a different tokens by Oxiplate:
    /// - crate
    /// - self
    /// - Self
    /// - super
    pub(in crate::template::parser) fn parse_prevent_reserved_keywords()
    -> IdentifierNoReservedParser<'a> {
        IdentifierNoReservedParser {
            phantom_data: PhantomData,
        }
    }

    pub fn as_str(&self) -> &'a str {
        self.source.as_str()
    }

    pub fn source(&self) -> &'a Source<'a> {
        self.source
    }
}

impl ToTokens for Identifier<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ident = match self.source.as_str().to_ascii_lowercase().as_str() {
            // Keywords from <https://doc.rust-lang.org/reference/keywords.html>.
            // Prefix with `r#` so Rust will accept them as idents.
            "abstract" | "as" | "async" | "await" | "become" | "box" | "break" | "const"
            | "continue" | "crate" | "do" | "dyn" | "else" | "enum" | "extern" | "false"
            | "final" | "fn" | "for" | "gen" | "if" | "impl" | "in" | "let" | "loop" | "macro"
            | "macro_rules" | "match" | "mod" | "move" | "mut" | "override" | "priv" | "pub"
            | "ref" | "return" | "static" | "struct" | "trait" | "true" | "try" | "type"
            | "typeof" | "union" | "unsafe" | "unsized" | "use" | "virtual" | "where" | "while"
            | "yield" => Ident::new_raw(self.source.as_str(), self.source.span_token()),

            _ => Ident::new(self.source.as_str(), self.source.span_token()),
        };

        tokens.append_all(quote! { #ident });
    }
}

pub(in crate::template::parser) struct IdentifierParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for IdentifierParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = &'a Token<'a>;
    type Output = Identifier<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        take(TokenKind::Ident)
    }

    #[inline]
    fn convert(&self, token: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(Identifier {
            source: token.source(),
        })
    }
}

/// Parses an identifier while returning an error for reserved keywords.
/// Reserved keywords apply specifically to keywords
/// that are parsed a different tokens by Oxiplate:
/// - crate
/// - self
/// - Self
/// - super
pub(in crate::template::parser) struct IdentifierNoReservedParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for IdentifierNoReservedParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Identifier<'a>;

    /// Parses an identifier while returning an error for reserved keywords.
    /// Reserved keywords apply specifically to keywords
    /// that are parsed a different tokens by Oxiplate:
    /// - crate
    /// - self
    /// - Self
    /// - super
    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let backup_tokens = tokens.clone();
        let (tokens, token) = alt((
            take(TokenKind::Ident),
            take(TokenKind::Crate),
            take(TokenKind::SelfCurrentType),
            take(TokenKind::SelfCurrentModule),
            take(TokenKind::Super),
        ))
        .parse(tokens)?;

        if !matches!(token.kind(), TokenKind::Ident) {
            return cut("This is a reserved keyword", fail()).parse(backup_tokens);
        }

        let source = token.source();

        Ok((tokens, Identifier { source }))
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

#[derive(Debug)]
pub(in crate::template::parser) struct PathInExpression<'a> {
    separator: Option<Separator<'a>>,
    segment: PathExprSegment<'a>,
    additional_segments: Vec<(Separator<'a>, PathExprSegment<'a>)>,
}
impl<'a> PathInExpression<'a> {
    pub(in crate::template::parser) fn new(
        separator: Option<Separator<'a>>,
        segment: PathExprSegment<'a>,
        additional_segments: Vec<(Separator<'a>, PathExprSegment<'a>)>,
    ) -> Self {
        Self {
            separator,
            segment,
            additional_segments,
        }
    }

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-PathInExpression>
    pub(in crate::template::parser) fn parser() -> PathParser<'a> {
        PathParser {
            phantom_data: PhantomData,
        }
    }

    /// Whether this path is a lone identifier/keyword without `::`.
    pub(in crate::template::parser) fn is_ident_or_keyword(&self) -> bool {
        self.separator.is_none() && self.additional_segments.is_empty()
    }

    pub(super) fn template_field(&self, state: &State) -> Option<&Identifier<'_>> {
        if self.separator.is_some() || !self.additional_segments.is_empty() {
            return None;
        }

        let PathIdentSegment::Identifier(identifier) = &self.segment.ident_segment else {
            return None;
        };

        if !state.local_variables.contains(identifier.as_str())
            && state.fields.contains(identifier.as_str())
        {
            Some(identifier)
        } else {
            None
        }
    }

    /// Get the `Source` for the entire path.
    pub(in crate::template::parser) fn source(&self) -> Source<'a> {
        let mut source = if let Some(separator) = &self.separator {
            separator
                .0
                .clone()
                .merge(&self.segment.source(), "Segment expected after separator")
        } else {
            self.segment.source()
        };

        for (separator, segment) in &self.additional_segments {
            source = source
                .merge(&separator.0, "Separator expected after segment")
                .merge(&segment.source(), "Segment expected after separator");
        }

        source
    }
}

impl<'a> ToTokensWithState<'a> for PathInExpression<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        let span = self.segment.source().span_token();
        if let Some(identifier) = self.template_field(state) {
            (
                quote_spanned! {span=> self.#identifier },
                EstimatedLength::new(1),
            )
        } else {
            let separator = &self.separator;
            let segment = &self.segment.to_tokens_with_state(state).0;
            let mut tokens = quote! { #separator #segment };
            for (separator, segment) in &self.additional_segments {
                let segment = segment.to_tokens_with_state(state).0;
                tokens.append_all(quote! { #separator #segment });
            }
            (tokens, EstimatedLength::new(1))
        }
    }
}

impl<'a> From<PathInExpression<'a>> for Expression<'a> {
    fn from(value: PathInExpression<'a>) -> Self {
        Expression::Path(value)
    }
}

pub(in crate::template::parser) struct PathParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for PathParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (
        Option<&'a Token<'a>>,
        PathExprSegment<'a>,
        Vec<(&'a Token<'a>, PathExprSegment<'a>)>,
    );
    type Output = PathInExpression<'a>;

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (
            ignore_recoverable_errors(take(TokenKind::PathSeparator)),
            PathExprSegment::parser(),
            many0((take(TokenKind::PathSeparator), PathExprSegment::parser())),
        )
    }

    #[inline]
    fn convert(
        &self,
        (separator, segment, additional_segments): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let separator = separator.map(|separator| Separator(separator.source().clone()));
        let additional_segments = additional_segments
            .into_iter()
            .map(|(separator, segment)| (Separator(separator.source().clone()), segment))
            .collect();

        Ok(PathInExpression {
            separator,
            segment,
            additional_segments,
        })
    }
}

#[derive(Debug)]
pub(in crate::template::parser) struct Separator<'a>(Source<'a>);

impl<'a> Separator<'a> {
    fn source(&self) -> &Source<'a> {
        &self.0
    }
}

impl ToTokens for Separator<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let span = self.0.span_token();
        tokens.append_all(quote_spanned! {span=> :: });
    }
}

macro_rules! keyword {
    ($name:ident, $parser:ident, $keyword:expr) => {
        #[derive(Debug)]
        pub(in crate::template::parser) struct $name<'a> {
            source: Source<'a>,
        }

        impl<'a> $name<'a> {
            pub(in crate::template::parser) fn parser() -> $parser<'a> {
                $parser {
                    phantom_data: PhantomData,
                }
            }

            pub(in crate::template::parser) fn source(&self) -> &Source<'a> {
                &self.source
            }
        }

        impl<'a> ToTokensWithState<'a> for $name<'a> {
            fn to_tokens_with_state(&self, _state: &State<'a>) -> BuiltTokens {
                let span = self.source.span_token();

                (quote_spanned! {span=> $keyword }, EstimatedLength::new(0))
            }
        }

        pub(in crate::template::parser) struct $parser<'a> {
            phantom_data: PhantomData<&'a ()>,
        }

        impl<'a> Parser<'a> for $parser<'a> {
            type TokenKind = TokenKind;
            type IntermediateOutput = &'a Token<'a>;
            type Output = $name<'a>;

            #[inline]
            fn parser(
                &self,
            ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>
            {
                take(TokenKind::$name)
            }

            #[inline]
            fn convert(
                &self,
                keyword: Self::IntermediateOutput,
            ) -> Result<Self::Output, Error<'a>> {
                Ok($name {
                    source: keyword.source().to_owned(),
                })
            }
        }
    };
}

keyword!(Super, SuperParser, super);
keyword!(SelfCurrentModule, SelfCurrentModuleParser, self);
keyword!(SelfCurrentType, SelfCurrentTypeParser, Self);
keyword!(Crate, CrateParser, crate);
