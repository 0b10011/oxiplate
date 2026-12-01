mod comment;
mod expression;
mod kind;
mod plaintext;
mod r#static;

use std::mem::take;

use self::comment::consume_comment;
use self::expression::{consume_expression_token, consume_ident};
pub(crate) use self::kind::{
    TagKind, TokenKind, WhitespaceAdjustmentTagPreference, WhitespacePreference,
};
use self::plaintext::{consume_endplaintext_tag, consume_plaintext};
use self::r#static::{consume_possible_tag_start, consume_static_text, consume_static_whitespace};
use crate::Source;
pub(crate) use crate::tokenizer::Eof;
use crate::tokenizer::{BufferedSource, UnexpectedTokenError};

pub(crate) type Token<'a> = crate::tokenizer::Token<'a, TokenKind>;
pub(crate) type TokenSlice<'a> = crate::tokenizer::TokenSlice<'a, TokenKind>;

type Res<'a> = (Option<Context>, NextTokens<'a>);

type NextTokens<'a> = Result<(Token<'a>, Option<Token<'a>>), UnexpectedTokenError<'a>>;

/// See: <https://doc.rust-lang.org/reference/whitespace.html>
macro_rules! whitespace {
    () => {
        '\u{0009}' // (horizontal tab, '\t')
        | '\u{000A}' // (line feed, '\n')
        | '\u{000B}' // (vertical tab)
        | '\u{000C}' // (form feed)
        | '\u{000D}' // (carriage return, '\r')
        | '\u{0020}' // (space, ' ')
        | '\u{0085}' // (next line)
        | '\u{200E}' // (left-to-right mark)
        | '\u{200F}' // (right-to-left mark)
        | '\u{2028}' // (line separator)
        | '\u{2029}' // (paragraph separator)
    };
}

pub(super) use whitespace;

struct StaticMerger<'a> {
    tokens: Tokens<'a>,
    leading_whitespace: Option<Source<'a>>,
    static_text: Option<Source<'a>>,
    trailing_whitespace: Option<Source<'a>>,
    #[expect(clippy::option_option)]
    next_token: Option<Option<Result<Token<'a>, UnexpectedTokenError<'a>>>>,
}

impl<'a> Iterator for StaticMerger<'a> {
    type Item = Result<Token<'a>, UnexpectedTokenError<'a>>;

    #[expect(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        #[expect(clippy::enum_glob_use)]
        use TokenKind::*;

        let mut eof = false;
        loop {
            if self.next_token.is_some() || eof {
                if let Some(leading_whitespace) = take(&mut self.leading_whitespace) {
                    return Some(Ok(Token::new(
                        TokenKind::StaticWhitespace,
                        &leading_whitespace,
                        None,
                    )));
                }

                if let Some(static_text) = take(&mut self.static_text) {
                    return Some(Ok(Token::new(TokenKind::StaticText, &static_text, None)));
                }

                if let Some(trailing_whitespace) = take(&mut self.trailing_whitespace) {
                    return Some(Ok(Token::new(
                        TokenKind::StaticWhitespace,
                        &trailing_whitespace,
                        None,
                    )));
                }

                if let Some(token) = take(&mut self.next_token) {
                    return token;
                }

                // This block is only accessible
                // if EOF has been reached
                // or `next_token` is present.
                // Since the next token is handled
                // in the previous if statement,
                // the only way to make it this far
                // is if EOF has been reached.
                break;
            }

            match self.tokens.next() {
                Some(Ok(token)) => match token.kind() {
                    StaticText => {
                        if let Some(static_text) = take(&mut self.static_text) {
                            self.static_text = Some(
                                static_text
                                    .merge_some(
                                        self.trailing_whitespace.as_ref(),
                                        "Whitespace expected after static text",
                                    )
                                    .merge(
                                        token.source(),
                                        "Static text expected after existing static text",
                                    ),
                            );
                            self.trailing_whitespace = None;
                        } else {
                            self.static_text =
                                Some(token.source().clone().append_to_leading_whitespace(
                                    take(&mut self.trailing_whitespace),
                                    "Static text expected after whitespace",
                                ));
                        }
                    }
                    StaticWhitespace => {
                        if self.static_text.is_some() {
                            if let Some(trailing_whitespace) = take(&mut self.trailing_whitespace) {
                                self.trailing_whitespace = Some(trailing_whitespace.merge(
                                    token.source(),
                                    "Static whitespace expected after existing static whitespace",
                                ));
                            } else {
                                self.trailing_whitespace = Some(token.source().clone());
                            }
                        } else {
                            if let Some(leading_whitespace) = take(&mut self.leading_whitespace) {
                                self.leading_whitespace = Some(leading_whitespace.merge(
                                    token.source(),
                                    "Static whitespace expected after existing static whitespace",
                                ));
                            } else {
                                self.leading_whitespace = Some(token.source().clone());
                            }
                        }
                    }
                    TagStart {
                        whitespace_preference:
                            WhitespacePreference::Remove | WhitespacePreference::Replace,
                        ..
                    }
                    | WhitespaceAdjustmentTag { .. } => self.next_token = Some(Some(Ok(token))),
                    TagStart {
                        whitespace_preference: WhitespacePreference::Indifferent,
                        ..
                    }
                    | TagEnd { .. }
                    | Comment
                    | Ident
                    | PathSeparator
                    | SelfCurrentModule
                    | SelfCurrentType
                    | Super
                    | Crate
                    | Bool(_)
                    | Char(_)
                    | Float
                    | BinLiteral
                    | OctLiteral
                    | HexLiteral
                    | DecLiteral
                    | String(_)
                    | RawString(_)
                    | Apostrophe
                    | OpenParenthese
                    | CloseParenthese
                    | OpenBracket
                    | CloseBracket
                    | OpenBrace
                    | CloseBrace
                    | Or
                    | And
                    | NotEq
                    | Eq
                    | LessThanOrEqualTo
                    | LessThan
                    | GreaterThanOrEqualTo
                    | GreaterThan
                    | Plus
                    | Minus
                    | Asterisk
                    | ForwardSlash
                    | Percent
                    | Tilde
                    | Comma
                    | Ampersand
                    | Exclamation
                    | Period
                    | VerticalBar
                    | Colon
                    | Semicolon
                    | Equal
                    | At
                    | QuestionMark
                    | RangeExclusive
                    | RangeInclusive => {
                        // Next token doesn't change preceding whitespace;
                        // append that whitespace to the static text.
                        if let Some(static_text) = take(&mut self.static_text) {
                            self.static_text = Some(static_text.merge_some(
                                self.trailing_whitespace.as_ref(),
                                "Whitespace expected after static text",
                            ));
                            self.trailing_whitespace = None;
                        } else {
                            self.static_text = take(&mut self.trailing_whitespace);
                        }

                        // Set the next token.
                        self.next_token = Some(Some(Ok(token)));
                    }
                },
                err @ Some(Err(_)) => self.next_token = Some(err),
                None => eof = true,
            }
        }

        None
    }
}

pub(crate) fn tokens_and_eof(template: Source) -> (Vec<Result<Token, UnexpectedTokenError>>, Eof) {
    let tokens = Tokens::new(template);
    let eof = tokens.source.eof();
    let tokens = StaticMerger {
        tokens,
        leading_whitespace: None,
        static_text: None,
        trailing_whitespace: None,
        next_token: None,
    };

    (tokens.collect(), eof)
}

#[derive(Debug)]
pub(crate) struct Tokens<'a> {
    source: BufferedSource<'a>,
    context: Context,
    char_pair_stack: Vec<CharPairKind>,
    next_token: Option<Token<'a>>,
}

impl<'a> Tokens<'a> {
    pub fn new(template: Source<'a>) -> Self {
        Self {
            source: template.into(),
            context: Context::Static,
            char_pair_stack: vec![],
            next_token: None,
        }
    }

    /// Get the updated context and next 1 or 2 tokens.
    pub(self) fn context_and_tokens(&mut self) -> Option<(Option<Context>, NextTokens<'a>)> {
        let context_and_tokens = match self.context {
            Context::Static => match self.source.next()? {
                '{' => consume_possible_tag_start(&mut self.source),
                whitespace!() => consume_static_whitespace(&mut self.source),
                #[cfg(feature = "_unreachable")]
                '@' => {
                    let source = self.source.consume().expect("Should contain `@`");
                    (None, Ok((Token::new(TokenKind::At, &source, None), None)))
                }
                #[cfg(feature = "_unreachable")]
                '?' => {
                    let source = self.source.consume().expect("Should contain `?`");
                    (
                        None,
                        Err(UnexpectedTokenError::new("Unexpected `?`", source)),
                    )
                }
                _ => consume_static_text(&mut self.source),
            },
            Context::Comment => {
                let (new_context, token) = match self.source.next()? {
                    '-' => consume_possible_tag_end_whitespace_adjustment(
                        &mut self.source,
                        None,
                        &TagKind::Comment,
                        !self.char_pair_stack.is_empty(),
                        WhitespacePreference::Remove,
                        &self.context,
                    ),
                    '_' => consume_possible_tag_end_whitespace_adjustment(
                        &mut self.source,
                        None,
                        &TagKind::Comment,
                        !self.char_pair_stack.is_empty(),
                        WhitespacePreference::Replace,
                        &self.context,
                    ),
                    '#' => consume_possible_tag_end(
                        &mut self.source,
                        None,
                        TagKind::Comment,
                        !self.char_pair_stack.is_empty(),
                        &self.context,
                    ),
                    _char => consume_comment(&mut self.source),
                };
                (new_context, token)
            }
            Context::StatementTagStart => {
                let (mut new_context, token) = consume_expression_token(
                    &mut self.source,
                    !self.char_pair_stack.is_empty(),
                    &TagKind::Statement,
                    &self.context,
                )?;

                if new_context.is_none() {
                    new_context = Some(Context::Statement);
                }

                (new_context, token)
            }
            Context::Statement | Context::PlainTextStatement => consume_expression_token(
                &mut self.source,
                !self.char_pair_stack.is_empty(),
                &TagKind::Statement,
                &self.context,
            )?,
            Context::PlainText => match self.source.next()? {
                '{' => consume_endplaintext_tag(&mut self.source),
                whitespace!() => consume_static_whitespace(&mut self.source),
                _char => consume_plaintext(&mut self.source),
            },
            Context::Writ => consume_expression_token(
                &mut self.source,
                !self.char_pair_stack.is_empty(),
                &TagKind::Writ,
                &self.context,
            )?,
        };

        Some(context_and_tokens)
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Result<Token<'a>, UnexpectedTokenError<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next_token.is_some() {
            let next_token =
                take(&mut self.next_token).expect("Just checked if a value was contained");
            return Some(Ok(next_token));
        }

        let (new_context, tokens) = self.context_and_tokens()?;

        if let Some(new_context) = new_context {
            self.context = new_context;
        }

        let token = match tokens {
            Ok((token, next_token)) => {
                self.next_token = next_token;
                token
            }
            Err(err) => return Some(Err(err)),
        };

        // Ensure all char pairs are matched.
        let char_pair_check = match token.kind() {
            TokenKind::OpenBrace => {
                self.char_pair_stack.push(CharPairKind::Brace);
                None
            }
            TokenKind::OpenBracket => {
                self.char_pair_stack.push(CharPairKind::Bracket);
                None
            }
            TokenKind::OpenParenthese => {
                self.char_pair_stack.push(CharPairKind::Parenthese);
                None
            }
            TokenKind::CloseBrace => Some((
                matches!(self.char_pair_stack.last(), Some(CharPairKind::Brace)),
                "Expected `}`",
            )),
            TokenKind::CloseBracket => Some((
                matches!(self.char_pair_stack.last(), Some(CharPairKind::Bracket)),
                "Expected `]`",
            )),
            TokenKind::CloseParenthese => Some((
                matches!(self.char_pair_stack.last(), Some(CharPairKind::Parenthese)),
                "Expected `)`",
            )),
            _ => None,
        };

        if let Some((char_pair_matched, error_message)) = char_pair_check {
            if char_pair_matched {
                self.char_pair_stack.pop();
            } else {
                return Some(Err(UnexpectedTokenError::new(
                    error_message,
                    token.source().clone(),
                )));
            }
        }

        Some(Ok(token))
    }
}

#[derive(Debug)]
enum Context {
    Comment,
    StatementTagStart,
    Statement,
    PlainTextStatement,
    PlainText,
    Static,
    Writ,
}

#[derive(Debug)]
enum CharPairKind {
    /// `{` and `}`
    Brace,

    /// `[` and `]`
    Bracket,

    /// `(` and `)`
    Parenthese,
}

fn consume_possible_tag_end<'a>(
    source: &mut BufferedSource<'a>,
    leading_whitespace: Option<Source<'a>>,
    tag_end_kind: TagKind,
    has_unclosed_char_pairs: bool,
    current_context: &Context,
) -> Res<'a> {
    if has_unclosed_char_pairs || source.peek() != Some('}') {
        let source = source
            .consume()
            .expect("Buffer should contain `}`, `%`, or `#`");

        let kind = match tag_end_kind {
            TagKind::Writ => TokenKind::CloseBrace,
            TagKind::Statement => TokenKind::Percent,
            TagKind::Comment => TokenKind::Comment,
        };

        return (
            None,
            Ok((Token::new(kind, &source, leading_whitespace), None)),
        );
    }

    let _ = source.next();
    let source = source
        .consume()
        .expect("Buffer should contain `}}`, `%}`, or `#}`");

    let new_context = if matches!(current_context, Context::PlainTextStatement) {
        Context::PlainText
    } else {
        Context::Static
    };

    (
        Some(new_context),
        Ok((
            Token::new(
                TokenKind::TagEnd {
                    kind: tag_end_kind,
                    whitespace_preference: WhitespacePreference::Indifferent,
                },
                &source,
                leading_whitespace,
            ),
            None,
        )),
    )
}

fn consume_possible_tag_end_whitespace_adjustment<'a>(
    source: &mut BufferedSource<'a>,
    leading_whitespace: Option<Source<'a>>,
    in_tag_kind: &TagKind,
    has_unclosed_char_pairs: bool,
    whitespace_preference: WhitespacePreference,
    current_context: &Context,
) -> Res<'a> {
    let tag_end_kind = match source.peek_2() {
        Some(['}', '}']) => Some(TagKind::Writ),
        Some(['%', '}']) => Some(TagKind::Statement),
        Some(['#', '}']) => Some(TagKind::Comment),
        _ => None,
    };

    // Handle non-comment close tags in comments.
    if let TagKind::Comment = in_tag_kind {
        if let Some(TagKind::Statement | TagKind::Writ) = tag_end_kind {
            return (
                None,
                Ok((
                    Token::new(
                        TokenKind::Comment,
                        &source.consume().expect("Buffer should contain `-` or `_`"),
                        leading_whitespace,
                    ),
                    None,
                )),
            );
        }
    }

    if has_unclosed_char_pairs || tag_end_kind.is_none() {
        #[allow(clippy::enum_glob_use)]
        use TagKind::*;
        #[allow(clippy::enum_glob_use)]
        use WhitespacePreference::*;
        let kind = match (whitespace_preference, in_tag_kind) {
            (Indifferent, _) => unreachable!(
                "Tag end parser for whitespace adjustment should never be called when indifferent \
                 about whitespace"
            ),
            (Remove, Writ | Statement) => TokenKind::Minus,
            (Replace, Writ | Statement) => {
                let (new_context, result) = consume_ident(source, leading_whitespace);

                return (new_context, result.map(|token| (token, None)));
            }
            (Remove | Replace, Comment) => TokenKind::Comment,
        };

        let source = source.consume().expect("Buffer should contain `-` or `_`");

        return (
            None,
            Ok((Token::new(kind, &source, leading_whitespace), None)),
        );
    }

    unchecked_consume_tag_end_whitespace_adjustment(
        source,
        leading_whitespace,
        in_tag_kind,
        tag_end_kind.expect("`None` should have just been checked for"),
        whitespace_preference,
        current_context,
    )
}

/// IMPORTANT: Call `consume_possible_tag_end_whitespace_adjustment()` instead.
///
/// This will consume the next two characters
/// without verifying they match the end tag specified.
/// The other function will take care of validation,
/// and handle comments better.
///
/// This function is separated out
/// to cover an otherwise uncoverable edge case
/// with a mismatched end tag within a comment.
fn unchecked_consume_tag_end_whitespace_adjustment<'a>(
    source: &mut BufferedSource<'a>,
    leading_whitespace: Option<Source<'a>>,
    in_tag_kind: &TagKind,
    tag_end_kind: TagKind,
    whitespace_preference: WhitespacePreference,
    current_context: &Context,
) -> Res<'a> {
    let _ = source.next();
    let _ = source.next();

    let source = source
        .consume()
        .expect("Buffer should contain `_}}`, `_%}`, `_#}`, `-}}`, `-%}`, or `-#}`");

    if tag_end_kind == *in_tag_kind {
        // Ending current tag

        let new_context = if matches!(current_context, Context::PlainTextStatement) {
            Context::PlainText
        } else {
            Context::Static
        };

        (
            Some(new_context),
            Ok((
                Token::new(
                    TokenKind::TagEnd {
                        kind: tag_end_kind,
                        whitespace_preference,
                    },
                    &source,
                    leading_whitespace,
                ),
                None,
            )),
        )
    } else {
        // Ending wrong tag
        let message = match in_tag_kind {
            TagKind::Writ => "Expected `}}`, `-}}`, or `_}}`",
            TagKind::Statement => "Expected `%}`, `-%}`, or `_%}`",
            TagKind::Comment => {
                unreachable!("Comment should treat anything other than `#}}` as comment text")
            }
        };
        (
            None,
            Err(UnexpectedTokenError::new(
                message,
                source.append_to_leading_whitespace(
                    leading_whitespace,
                    "Tag end with whitespace adjustment should follow whitespace",
                ),
            )),
        )
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use proc_macro2::Span;
    use syn::LitStr;

    use super::{TagKind, WhitespacePreference};
    use crate::Source;
    use crate::source::{SourceOwned, test_source};
    use crate::template::tokenizer::Context;
    use crate::tokenizer::BufferedSource;

    #[test]
    fn test() {
        let span = Span::mixed_site();
        let string = "a {# whoa #} \n\thello \t\n{{ name }} b";
        assert_eq!(
            super::Tokens::new(Source::new(&SourceOwned::new(
                &LitStr::new(string, span),
                span,
                None
            )))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>(),
            vec![
                "StaticText[a]",
                "StaticWhitespace[ ]",
                "TagStart { kind: Comment, whitespace_preference: Indifferent }[{#]",
                "Comment[ whoa ]",
                "TagEnd { kind: Comment, whitespace_preference: Indifferent }[#}]",
                "StaticWhitespace[ \n\t]",
                "StaticText[hello]",
                "StaticWhitespace[ \t\n]",
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "Ident[name]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
                "StaticWhitespace[ ]",
                "StaticText[b]",
            ],
        );
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: Tag end parser for whitespace \
                      adjustment should never be called when indifferent about whitespace"]
    fn consume_possible_tag_end_whitespace_indifferent() {
        test_source!(source = "hello world");

        let (new_context, result) = super::consume_possible_tag_end_whitespace_adjustment(
            &mut source.into(),
            None,
            &TagKind::Writ,
            false,
            WhitespacePreference::Indifferent,
            &Context::Writ,
        );

        assert!(new_context.is_none());
        result.unwrap();
    }

    #[test]
    fn consume_possible_tag_end_whitespace_mismatched() {
        test_source!(source = "-%}");
        let mut buffer: BufferedSource = source.into();
        let _ = buffer.next();

        let (new_context, result) = super::consume_possible_tag_end_whitespace_adjustment(
            &mut buffer,
            None,
            &TagKind::Writ,
            false,
            WhitespacePreference::Remove,
            &Context::Writ,
        );

        assert!(new_context.is_none());

        let error = result.expect_err("Result should be an error");
        assert_eq!(error.message(), "Expected `}}`, `-}}`, or `_}}`")
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: Comment should treat anything \
                      other than `#}` as comment text"]
    fn consume_possible_tag_end_whitespace_mismatched_comment() {
        test_source!(source = "-%}");
        let mut buffer: BufferedSource = source.into();
        let _ = buffer.next();

        let (new_context, result) = super::unchecked_consume_tag_end_whitespace_adjustment(
            &mut buffer,
            None,
            &TagKind::Comment,
            TagKind::Statement,
            WhitespacePreference::Remove,
            &Context::Comment,
        );

        assert!(new_context.is_none());

        let _ = result.unwrap();
    }
}
