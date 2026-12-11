use super::comment::comment;
use super::statement::{StatementKind, statement};
use super::r#static::StaticType;
use super::writ::writ;
use super::{Statement, Static, Writ};
use crate::parser::Never;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::{TagKind, WhitespacePreference};

pub(super) enum ItemToken {
    StaticText(TokenStream, EstimatedLength),
    DynamicText(TokenStream, EstimatedLength),
    Comment,
    Statement(TokenStream, EstimatedLength, NeedsNewScope),
}

pub(super) enum NeedsNewScope {
    True,
    False,
}

/// One piece of a template.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum Item<'a> {
    /// A private comment that should be discarded from the final output.
    Comment(Source<'a>),

    /// An expression that should be evaluated and output.
    Writ(Writ<'a>),

    /// A statement that should be evaluated.
    Statement(Statement<'a>),

    /// Static text that should be output as-is,
    /// except whitespace that may not be in some contexts.
    Static(Static<'a>, StaticType),

    /// Whitespace that could be collapsed or removed.
    Whitespace(Static<'a>),

    /// A template error encountered during compliation.
    CompileError {
        message: String,
        error_source: Source<'a>,
        consumed_source: Source<'a>,
    },
}

impl<'a> Item<'a> {
    pub(super) fn source(&self) -> &Source<'a> {
        match self {
            Self::Comment(source)
            | Self::CompileError {
                consumed_source: source,
                ..
            } => source,
            Self::Writ(writ) => writ.source(),
            Self::Statement(statement) => statement.source(),
            Self::Static(text, _static_type) => &text.1,
            Self::Whitespace(text) => &text.1,
        }
    }

    pub(super) fn to_token<'b: 'a>(&'a self, state: &mut State<'b>) -> ItemToken {
        match self {
            Item::Comment(_source) => ItemToken::Comment,
            Item::Writ(writ) => {
                let (text, estimated_length) = writ.to_tokens_with_state(state);
                state.has_content = true;
                ItemToken::DynamicText(text, estimated_length)
            }
            Item::Statement(statement) => {
                let (statement_tokens, estimated_length) = statement.to_tokens(state);
                state.has_content = true;

                let needs_new_scope = if let StatementKind::Let(statement) = &statement.kind {
                    state.local_variables.add(
                        statement
                            .variables()
                            .iter()
                            .map(ToString::to_string)
                            .collect(),
                    );
                    NeedsNewScope::True
                } else {
                    NeedsNewScope::False
                };

                ItemToken::Statement(
                    quote! { #statement_tokens },
                    estimated_length,
                    needs_new_scope,
                )
            }
            Item::Static(text, _static_type) => {
                let (text, estimated_length) = text.to_tokens_with_state(state);
                state.has_content = true;
                ItemToken::StaticText(text, estimated_length)
            }
            Item::Whitespace(whitespace) => {
                if whitespace.0.is_empty() {
                    ItemToken::Comment
                } else {
                    let (text, estimated_length) = whitespace.to_tokens_with_state(state);
                    ItemToken::StaticText(text, estimated_length)
                }
            }
            Item::CompileError {
                message,
                error_source,
                consumed_source: _,
            } => {
                let span = error_source.span_token();
                ItemToken::Statement(
                    quote_spanned! {span=> compile_error!(#message); },
                    EstimatedLength::new(0),
                    NeedsNewScope::False,
                )
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct TagOpen<'a> {
    source: Source<'a>,
    kind: TagKind,
    whitespace_preference: WhitespacePreference,
}

impl<'a> TagOpen<'a> {
    fn source(&self) -> &Source<'a> {
        &self.source
    }
}

pub(in crate::template::parser) fn parse_tag<'a>() -> TagParser<'a> {
    TagParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct TagParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TagParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Vec<Item<'a>>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, (leading_whitespace, open, source)) = tag_start().parse(tokens)?;

        let (tokens, (tag, trailing_whitespace)) = match open.kind {
            TagKind::Writ => {
                cut("Expected an expression or escaper", writ(source)).parse(tokens)?
            }
            TagKind::Statement => cut("Expected a statement", statement(source)).parse(tokens)?,
            TagKind::Comment => cut("Expected a comment", comment(source)).parse(tokens)?,
        };

        let mut items = vec![];

        if let Some(leading_whitespace) = leading_whitespace {
            items.push(leading_whitespace);
        }

        items.push(tag);

        if let Some(trailing_whitespace) = trailing_whitespace {
            items.push(trailing_whitespace);
        }

        Ok((tokens, items))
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

pub(in crate::template::parser) fn tag_start<'a>() -> TagStartParser<'a> {
    TagStartParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct TagStartParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TagStartParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = (Option<Item<'a>>, TagOpen<'a>, Source<'a>);

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, (leading_whitespace, open)) = (
            ignore_recoverable_errors(take(TokenKind::StaticWhitespace)),
            tag_open(),
        )
            .parse(tokens)?;

        let (whitespace, removed_whitespace) = match open.whitespace_preference {
            WhitespacePreference::Replace => {
                if leading_whitespace
                    .as_ref()
                    .is_none_or(|whitespace| whitespace.source().as_str().is_empty())
                {
                    let source = open.source().clone();
                    let consumed_source = source.with_collapsed_to_start_full();
                    let error_source = source.clone();
                    return Ok((
                        tokens,
                        (
                            Some(Item::CompileError {
                                message: "Whitespace replace character `_` used after \
                                          non-whitespace. Either add whitespace or change how \
                                          whitespace is handled before this tag."
                                    .to_owned(),
                                error_source,
                                consumed_source,
                            }),
                            open,
                            source,
                        ),
                    ));
                }

                (
                    leading_whitespace.map(|whitespace| Static(" ", whitespace.source().clone())),
                    None,
                )
            }
            WhitespacePreference::Remove => (None, leading_whitespace),
            WhitespacePreference::Indifferent => (
                leading_whitespace.map(|whitespace| {
                    Static(whitespace.source().as_str(), whitespace.source().clone())
                }),
                None,
            ),
        };

        let source = open.source().clone().append_to_some(
            removed_whitespace.map(|whitespace| whitespace.source().clone()),
            "Open tag expected after whitespace",
        );

        Ok((tokens, (whitespace.map(Item::Whitespace), open, source)))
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

pub(in crate::template::parser) fn parse_trailing_whitespace<'a>(
    end_tag: &'a Source<'a>,
    whitespace_preference: WhitespacePreference,
    allow_skipping_replacement: bool,
) -> TrailingWhitespaceParser<'a> {
    TrailingWhitespaceParser {
        end_tag,
        whitespace_preference,
        allow_skipping_replacement,
    }
}
pub(in crate::template::parser) struct TrailingWhitespaceParser<'a> {
    end_tag: &'a Source<'a>,
    whitespace_preference: WhitespacePreference,
    allow_skipping_replacement: bool,
}

impl<'a> Parser<'a> for TrailingWhitespaceParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = Option<Item<'a>>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        // Clone tokens to prevent taking anything until later
        let peek_tokens = tokens.clone();

        let (peek_tokens, trailing_whitespace) =
            ignore_recoverable_errors(take(TokenKind::StaticWhitespace)).parse(peek_tokens)?;

        let next_token = match peek_tokens.take() {
            Ok((_peek_tokens, next_token)) => Some(next_token),
            Err(err) => {
                if err.is_eof() {
                    None
                } else {
                    return Err(err.into());
                }
            }
        };

        if let Some(next_token) = next_token {
            let next_whitespace_preference = match next_token.kind() {
                TokenKind::TagStart {
                    whitespace_preference,
                    ..
                } => whitespace_preference.to_owned(),
                TokenKind::WhitespaceAdjustmentTag {
                    whitespace_preference,
                } => whitespace_preference.to_owned().into(),
                _ => WhitespacePreference::Indifferent,
            };

            match (&self.whitespace_preference, next_whitespace_preference) {
                (WhitespacePreference::Remove, WhitespacePreference::Replace)
                | (WhitespacePreference::Replace, WhitespacePreference::Remove) => {
                    let consumed_source = self.end_tag.with_collapsed_to_end();
                    let error_source = next_token.source().with_start(self.end_tag);
                    return Ok((
                        tokens,
                        Some(Item::CompileError {
                            message: "Mismatched whitespace adjustment characters".to_owned(),
                            error_source,
                            consumed_source,
                        }),
                    ));
                }
                (_, WhitespacePreference::Remove | WhitespacePreference::Replace)
                    // Whitesplace adjustment will be handled by the next tag,
                    // but empty whitespace needs to be returned
                    // so the caller knows not to return an error.
                    if trailing_whitespace.is_some() => {
                        let source = self.end_tag.with_collapsed_to_end();

                        return Ok((tokens, Some(Item::Whitespace(Static("", source)))));
                }
                _ => (),
            }
        }

        match self.whitespace_preference {
            WhitespacePreference::Replace => {
                let (tokens, trailing_whitespace) =
                    ignore_recoverable_errors(take(TokenKind::StaticWhitespace)).parse(tokens)?;

                let item = if let Some(trailing_whitespace) = trailing_whitespace {
                    Item::Whitespace(Static(" ", trailing_whitespace.source().clone()))
                } else if self.allow_skipping_replacement {
                    return Ok((tokens, None));
                } else {
                    let consumed_source = self.end_tag.with_collapsed_to_end();
                    let error_source = self.end_tag.clone();
                    Item::CompileError {
                        message: "Whitespace replace character `_` used before non-whitespace. \
                                  Either add whitespace or change how whitespace is handled after \
                                  this tag."
                            .to_owned(),
                        error_source,
                        consumed_source,
                    }
                };

                Ok((tokens, Some(item)))
            }
            WhitespacePreference::Remove => {
                let (tokens, trailing_whitespace) =
                    ignore_recoverable_errors(take(TokenKind::StaticWhitespace)).parse(tokens)?;
                Ok((
                    tokens,
                    trailing_whitespace.map(|whitespace| {
                        Item::Whitespace(Static("", whitespace.source().clone()))
                    }),
                ))
            }
            WhitespacePreference::Indifferent => Ok((tokens, None)),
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

pub(in crate::template::parser) fn tag_end<'a>(expected_kind: TagKind) -> TagEndParser<'a> {
    TagEndParser {
        expected_kind,
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct TagEndParser<'a> {
    expected_kind: TagKind,
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TagEndParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = (Option<Item<'a>>, Source<'a>);

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, token) = match tokens.clone().take() {
            Err(err) if err.is_eof() => {
                let message = match self.expected_kind {
                    TagKind::Writ => {
                        "End of file encountered while parsing a writ. Expected `}}`, `-}}`, or \
                         `_}}`"
                    }
                    TagKind::Statement => {
                        "End of file encountered while parsing a statement. Expected `%}`, `-%}`, \
                         or `_%}`"
                    }
                    TagKind::Comment => {
                        "End of file encountered while parsing a comment. Expected `#}`, `-#}`, or \
                         `_#}`"
                    }
                };
                return cut(message, fail()).parse(tokens);
            }
            result => result,
        }?;

        let TokenKind::TagEnd {
            kind,
            whitespace_preference,
        } = token.kind()
        else {
            let expected_end_tags = match self.expected_kind {
                TagKind::Writ => "`}}`, `-}}`, or `_}}`",
                TagKind::Statement => "`%}`, `-%}`, or `_%}`",
                TagKind::Comment => unreachable!(
                    "Comment should treat any token other than tag end as comment text"
                ),
            };
            return Err(Error::Unrecoverable {
                message: format!("Expected {expected_end_tags}"),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        };

        if *kind != self.expected_kind {
            let expected_end_tags = match self.expected_kind {
                TagKind::Writ => "`}}`, `-}}`, or `_}}`",
                TagKind::Statement => "`%}`, `-%}`, or `_%}`",
                TagKind::Comment => {
                    unreachable!(
                        "Comment should treat any tag end kind other than comment as comment text"
                    )
                }
            };
            return Err(Error::Unrecoverable {
                message: format!("Expected {expected_end_tags}"),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        }

        let (tokens, trailing_whitespace) =
            parse_trailing_whitespace(token.source(), whitespace_preference.to_owned(), false)
                .parse(tokens)?;

        Ok((tokens, (trailing_whitespace, token.source().clone())))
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

pub(in crate::template::parser) fn tag_open<'a>() -> TagOpenParser<'a> {
    TagOpenParser {
        phantom_data: PhantomData,
    }
}
pub(in crate::template::parser) struct TagOpenParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TagOpenParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = TagOpen<'a>;

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        let (tokens, token) = tokens.take()?;

        let TokenKind::TagStart {
            kind,
            whitespace_preference,
        } = token.kind()
        else {
            return Err(Error::Recoverable {
                message: "Not `TagStart` token".to_string(),
                source: token.source().clone(),
                previous_error: None,
                is_eof: false,
            });
        };

        Ok((
            tokens,
            TagOpen {
                source: token.source().clone(),
                kind: kind.clone(),
                whitespace_preference: whitespace_preference.clone(),
            },
        ))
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

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::tokenizer::Token;
    use crate::tokenizer::Eof;

    #[test]
    #[should_panic = "internal error: entered unreachable code: Comment should treat any token \
                      other than tag end as comment text"]
    fn tag_end_non_tag_end() {
        test_source!(source = "&");

        let eof = Eof::for_test(source.clone());
        let tokens = [Ok(Token::new(TokenKind::Ampersand, &source, None))];
        let tokens = TokenSlice::new(&tokens, &eof);

        let _ = tag_end(TagKind::Comment).parse(tokens).unwrap();
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: Comment should treat any tag end \
                      kind other than comment as comment text"]
    fn tag_end_non_comment_tag_end() {
        test_source!(source = "&");

        let eof = Eof::for_test(source.clone());
        let tokens = [Ok(Token::new(
            TokenKind::TagEnd {
                kind: TagKind::Writ,
                whitespace_preference: WhitespacePreference::Indifferent,
            },
            &source,
            None,
        ))];
        let tokens = TokenSlice::new(&tokens, &eof);

        let _ = tag_end(TagKind::Comment).parse(tokens).unwrap();
    }
}
