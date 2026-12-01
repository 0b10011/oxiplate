use std::mem::take;

use super::{Token, TokenKind};
use crate::Source;
use crate::template::tokenizer::WhitespacePreference;
use crate::tokenizer::UnexpectedTokenError;

pub(super) struct StaticMerger<'a, T>
where
    T: Iterator<Item = Result<Token<'a>, UnexpectedTokenError<'a>>>,
{
    tokens: T,
    leading_whitespace: Option<Source<'a>>,
    static_text: Option<Source<'a>>,
    trailing_whitespace: Option<Source<'a>>,
    #[expect(clippy::option_option)]
    next_token: Option<Option<Result<Token<'a>, UnexpectedTokenError<'a>>>>,
    should_have_leading_whitespace: bool,
}

impl<'a, T> StaticMerger<'a, T>
where
    T: Iterator<Item = Result<Token<'a>, UnexpectedTokenError<'a>>>,
{
    /// Build an iterator
    /// to merge consecutive static text/whitespace together
    /// into a single token.
    pub(super) fn new(tokens: T) -> Self {
        Self {
            tokens,
            leading_whitespace: None,
            static_text: None,
            trailing_whitespace: None,
            next_token: None,
            should_have_leading_whitespace: false,
        }
    }

    fn merge_trailing_whitespace(&mut self) {
        if let Some(static_text) = take(&mut self.static_text) {
            self.static_text = Some(static_text.merge_some(
                self.trailing_whitespace.as_ref(),
                "Whitespace expected after static text",
            ));
            self.trailing_whitespace = None;
        } else {
            self.static_text = take(&mut self.trailing_whitespace);
        }
    }

    fn append_whitespace(&mut self, whitespace_to_append: &Source<'a>) {
        if self.static_text.is_some()
            || self.trailing_whitespace.is_some()
            || !self.should_have_leading_whitespace
        {
            self.append_trailing_whitespace(whitespace_to_append);
        } else {
            self.append_leading_whitespace(whitespace_to_append);
        }
    }

    fn append_leading_whitespace(&mut self, whitespace_to_append: &Source<'a>) {
        if let Some(leading_whitespace) = take(&mut self.leading_whitespace) {
            self.leading_whitespace = Some(leading_whitespace.merge(
                whitespace_to_append,
                "Static whitespace expected after existing static whitespace",
            ));
        } else {
            self.leading_whitespace = Some(whitespace_to_append.clone());
        }
    }

    fn append_text(&mut self, text_to_append: &Source<'a>) {
        self.merge_trailing_whitespace();

        if let Some(static_text) = take(&mut self.static_text) {
            self.static_text = Some(static_text.merge(
                text_to_append,
                "Static text expected after existing static text",
            ));
        } else {
            self.static_text = Some(text_to_append.clone().append_to_leading_whitespace(
                take(&mut self.trailing_whitespace),
                "Static text expected after whitespace",
            ));
        }
    }

    fn append_trailing_whitespace(&mut self, whitespace_to_append: &Source<'a>) {
        if let Some(trailing_whitespace) = take(&mut self.trailing_whitespace) {
            self.trailing_whitespace = Some(trailing_whitespace.merge(
                whitespace_to_append,
                "Static whitespace expected after existing static whitespace",
            ));
        } else {
            self.trailing_whitespace = Some(whitespace_to_append.clone());
        }
    }
}

impl<'a, T> Iterator for StaticMerger<'a, T>
where
    T: Iterator<Item = Result<Token<'a>, UnexpectedTokenError<'a>>>,
{
    type Item = <T as Iterator>::Item;

    #[expect(clippy::too_many_lines)]
    fn next(&mut self) -> Option<Self::Item> {
        #[expect(clippy::enum_glob_use)]
        use TokenKind::*;

        let mut eof = false;
        loop {
            if self.next_token.is_some() || eof {
                if let Some(leading_whitespace) = take(&mut self.leading_whitespace) {
                    return Some(Ok(Token::new(StaticWhitespace, &leading_whitespace, None)));
                }

                if let Some(static_text) = take(&mut self.static_text) {
                    return Some(Ok(Token::new(StaticText, &static_text, None)));
                }

                if let Some(trailing_whitespace) = take(&mut self.trailing_whitespace) {
                    return Some(Ok(Token::new(StaticWhitespace, &trailing_whitespace, None)));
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
                        self.append_text(token.source());
                    }
                    StaticWhitespace => {
                        self.append_whitespace(token.source());
                    }
                    TagStart {
                        whitespace_preference:
                            WhitespacePreference::Remove | WhitespacePreference::Replace,
                        ..
                    }
                    | WhitespaceAdjustmentTag { .. } => {
                        self.next_token = Some(Some(Ok(token)));
                    }
                    TagEnd {
                        whitespace_preference: WhitespacePreference::Indifferent,
                        ..
                    } => {
                        self.next_token = Some(Some(Ok(token)));
                        self.should_have_leading_whitespace = false;
                        continue;
                    }
                    TagStart {
                        whitespace_preference: WhitespacePreference::Indifferent,
                        ..
                    }
                    | TagEnd {
                        whitespace_preference:
                            WhitespacePreference::Remove | WhitespacePreference::Replace,
                        ..
                    }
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
                        if self.static_text.is_some() {
                            self.merge_trailing_whitespace();
                        }
                        self.next_token = Some(Some(Ok(token)));
                    }
                },
                err @ Some(Err(_)) => self.next_token = Some(err),
                None => eof = true,
            }

            self.should_have_leading_whitespace = true;
        }

        None
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::tokenizer::Tokens;
    use crate::tokenizer::BufferedSource;

    #[test]
    fn consecutive_leading_whitespace() {
        test_source!(source = "  hello");
        let mut buffer: BufferedSource = source.clone().into();
        let mut raw_tokens = Vec::new();

        let _ = buffer.next();
        let space_1 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticWhitespace, &space_1, None)));

        let _ = buffer.next();
        let space_2 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticWhitespace, &space_2, None)));

        let _ = buffer.next_while(|char| matches!(char, 'a'..='z'));
        let hello = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticText, &hello, None)));

        assert_eq!(
            raw_tokens
                .iter()
                .map(|token| match token {
                    Ok(token) => format!("{:?}", token),
                    Err(err) => format!("{:?}", err),
                })
                .collect::<Vec<String>>(),
            vec![
                "StaticWhitespace[ ]",
                "StaticWhitespace[ ]",
                "StaticText[hello]",
            ]
        );

        let tokens = StaticMerger::new(raw_tokens.into_iter())
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(tokens, vec!["StaticText[  hello]",]);
    }

    #[test]
    fn consecutive_trailing_whitespace() {
        test_source!(source = "hello  ");
        let mut buffer: BufferedSource = source.clone().into();
        let mut raw_tokens = Vec::new();

        let _ = buffer.next_while(|char| matches!(char, 'a'..='z'));
        let hello = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticText, &hello, None)));

        let _ = buffer.next();
        let space_1 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticWhitespace, &space_1, None)));

        let _ = buffer.next();
        let space_2 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticWhitespace, &space_2, None)));

        assert_eq!(
            raw_tokens
                .iter()
                .map(|token| match token {
                    Ok(token) => format!("{:?}", token),
                    Err(err) => format!("{:?}", err),
                })
                .collect::<Vec<String>>(),
            vec![
                "StaticText[hello]",
                "StaticWhitespace[ ]",
                "StaticWhitespace[ ]",
            ]
        );

        let tokens = StaticMerger::new(raw_tokens.into_iter())
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(tokens, vec!["StaticText[hello]", "StaticWhitespace[  ]",]);
    }

    #[test]
    fn consecutive_text() {
        test_source!(source = "abc");
        let mut buffer: BufferedSource = source.clone().into();
        let mut raw_tokens = Vec::new();

        let _ = buffer.next();
        let char_1 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticText, &char_1, None)));

        let _ = buffer.next();
        let char_2 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticText, &char_2, None)));

        let _ = buffer.next();
        let char_3 = buffer.consume().unwrap();
        raw_tokens.push(Ok(Token::new(TokenKind::StaticText, &char_3, None)));

        assert_eq!(
            raw_tokens
                .iter()
                .map(|token| match token {
                    Ok(token) => format!("{:?}", token),
                    Err(err) => format!("{:?}", err),
                })
                .collect::<Vec<String>>(),
            vec!["StaticText[a]", "StaticText[b]", "StaticText[c]",]
        );

        let tokens = StaticMerger::new(raw_tokens.into_iter())
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(tokens, vec!["StaticText[abc]",]);
    }

    #[test]
    fn unchanged_whitespace_before_tag() {
        test_source!(source = r#"hello {{ "world" }}"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "StaticText[hello ]",
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"world\")[\"world\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
            ]
        );
    }

    #[test]
    fn replaced_whitespace_before_tag() {
        test_source!(source = r#"hello  {{_ "world" }}"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "StaticText[hello]",
                "StaticWhitespace[  ]",
                "TagStart { kind: Writ, whitespace_preference: Replace }[{{_]",
                "String(\"world\")[\"world\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
            ]
        );
    }

    #[test]
    fn removed_whitespace_before_tag() {
        test_source!(source = r#"hello  {{- "world" }}"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "StaticText[hello]",
                "StaticWhitespace[  ]",
                "TagStart { kind: Writ, whitespace_preference: Remove }[{{-]",
                "String(\"world\")[\"world\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
            ]
        );
    }

    #[test]
    fn unchanged_whitespace_between_tags() {
        test_source!(source = r#"{{ "hello" }} {{ "world" }}"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"hello\")[\"hello\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
                "StaticWhitespace[ ]",
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"world\")[\"world\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
            ]
        );
    }

    #[test]
    fn unchanged_whitespace_after_tag() {
        test_source!(source = r#"{{ "hello" }} world"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"hello\")[\"hello\"]",
                "TagEnd { kind: Writ, whitespace_preference: Indifferent }[}}]",
                "StaticText[ world]",
            ]
        );
    }

    #[test]
    fn replaced_whitespace_after_tag() {
        test_source!(source = r#"{{ "hello" _}}  world"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"hello\")[\"hello\"]",
                "TagEnd { kind: Writ, whitespace_preference: Replace }[_}}]",
                "StaticWhitespace[  ]",
                "StaticText[world]",
            ]
        );
    }

    #[test]
    fn removed_whitespace_after_tag() {
        test_source!(source = r#"{{ "hello" -}}  world"#);
        let tokens = StaticMerger::new(Tokens::new(source))
            .into_iter()
            .map(|token| match token {
                Ok(token) => format!("{:?}", token),
                Err(err) => format!("{:?}", err),
            })
            .collect::<Vec<String>>();

        assert_eq!(
            tokens,
            vec![
                "TagStart { kind: Writ, whitespace_preference: Indifferent }[{{]",
                "String(\"hello\")[\"hello\"]",
                "TagEnd { kind: Writ, whitespace_preference: Remove }[-}}]",
                "StaticWhitespace[  ]",
                "StaticText[world]",
            ]
        );
    }
}
