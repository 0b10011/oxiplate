use std::mem::take;

use crate::Source;
use crate::template::tokenizer::WhitespacePreference;
use super::TokenKind;
use crate::tokenizer::UnexpectedTokenError;

use super::{Token, Tokens};

pub(super) struct StaticMerger<'a> {
    tokens: Tokens<'a>,
    leading_whitespace: Option<Source<'a>>,
    static_text: Option<Source<'a>>,
    trailing_whitespace: Option<Source<'a>>,
    #[expect(clippy::option_option)]
    next_token: Option<Option<Result<Token<'a>, UnexpectedTokenError<'a>>>>,
}

impl<'a> StaticMerger<'a> {
    /// Build an iterator
    /// to merge consecutive static text/whitespace together
    /// into a single token.
    pub(super) fn new(tokens: Tokens<'a>) -> Self {
        Self  {
            tokens,
            leading_whitespace: None,
            static_text: None,
            trailing_whitespace: None,
            next_token: None,
        }
    }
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
                        StaticWhitespace,
                        &leading_whitespace,
                        None,
                    )));
                }

                if let Some(static_text) = take(&mut self.static_text) {
                    return Some(Ok(Token::new(StaticText, &static_text, None)));
                }

                if let Some(trailing_whitespace) = take(&mut self.trailing_whitespace) {
                    return Some(Ok(Token::new(
                        StaticWhitespace,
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
