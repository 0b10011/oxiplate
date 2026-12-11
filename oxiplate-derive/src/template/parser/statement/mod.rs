mod block;
mod escaper;
mod extends;
mod filter;
mod r#for;
mod helpers;
mod r#if;
mod include;
mod r#let;
mod r#match;
mod plaintext;

pub(crate) use self::escaper::DefaultEscaper;
use self::filter::FilterBlock;
use self::r#let::Let;
use self::plaintext::PlainText;
use super::expression::Identifier;
use super::item::tag_end;
use super::r#static::StaticType;
use super::template::parse_item;
use super::{Error, Item, Res};
use crate::parser::Never;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::TagKind;

#[derive(Debug)]
pub(crate) struct Statement<'a> {
    source: Source<'a>,
    pub(crate) kind: StatementKind<'a>,
}

#[derive(Debug)]
pub(crate) enum StatementKind<'a> {
    DefaultEscaper(DefaultEscaper<'a>),

    Extends(extends::Extends<'a>),
    Block(block::Block<'a>),
    Parent,
    EndBlock(Option<Identifier<'a>>),

    Include(include::Include<'a>),

    If(r#if::If<'a>),
    ElseIf(r#if::ElseIf<'a>),
    Else,
    EndIf,

    For(r#for::For<'a>),
    Continue(r#for::Continue<'a>),
    Break(r#for::Break<'a>),
    EndFor,

    Match(r#match::Match<'a>),
    Case(r#match::Case<'a>),
    EndMatch,

    Filter(FilterBlock<'a>),
    EndFilter,

    PlainText(PlainText<'a>),
    EndPlainText,

    Let(Let<'a>),
}

impl StatementKind<'_> {
    /// Whether this kind of statement is expected to appear in most statements.
    /// Useful for improving error messages
    /// when statements that are specially handled in some kinds of statements
    /// appear in other kinds of statements.
    pub fn expected_in_statements(&self) -> bool {
        match self {
            Self::Extends(_)
            | Self::Parent
            | Self::EndBlock(_)
            | Self::DefaultEscaper(_)
            | Self::ElseIf(_)
            | Self::Else
            | Self::EndIf
            | Self::EndFor
            | Self::Case(_)
            | Self::EndMatch
            | Self::EndFilter
            | Self::EndPlainText => false,

            Self::Block(_)
            | Self::Include(_)
            | Self::If(_)
            | Self::For(_)
            | Self::Continue(_)
            | Self::Break(_)
            | Self::Match(_)
            | Self::Filter(_)
            | Self::PlainText(_)
            | Self::Let(_) => true,
        }
    }
}

impl<'a> Statement<'a> {
    pub(super) fn source(&self) -> &Source<'a> {
        &self.source
    }

    pub(super) fn wrap_source(&mut self, prefix: Source<'a>, suffix: &Source<'a>) {
        self.source = prefix
            .merge(&self.source, "Prefix should be followed by source")
            .merge(suffix, "Suffix should follow source");
    }

    pub fn is_ended(&self, is_eof: bool) -> bool {
        #[allow(clippy::enum_glob_use)]
        use StatementKind::*;
        match &self.kind {
            Extends(_) => is_eof,
            Block(statement) => statement.is_ended,
            If(statement) => statement.is_ended,
            For(statement) => statement.is_ended,
            Match(statement) => statement.is_ended(),
            Filter(statement) => statement.is_ended(),
            PlainText(statement) => statement.is_ended(),
            DefaultEscaper(_) | Parent | EndBlock(_) | Include(_) | ElseIf(_) | Else | EndIf
            | Continue(_) | Break(_) | EndFor | Case(_) | EndMatch | Let(_) | EndFilter
            | EndPlainText => true,
        }
    }

    pub fn add_item(&mut self, item: Item<'a>) {
        #[allow(clippy::enum_glob_use)]
        use StatementKind::*;

        self.source = self
            .source
            .clone()
            .merge(item.source(), "Item should follow previous item");

        match &mut self.kind {
            Extends(statement) => statement.add_item(item),
            Block(statement) => statement.add_item(item),
            If(statement) => statement.add_item(item),
            For(statement) => statement.add_item(item),
            Match(statement) => statement.add_item(item),
            Filter(statement) => statement.add_item(item),
            PlainText(statement) => statement.add_item(item),
            DefaultEscaper(_) | Parent | EndBlock(_) | Include(_) | ElseIf(_) | Else | EndIf
            | Continue(_) | Break(_) | EndFor | Case(_) | EndMatch | Let(_) | EndFilter
            | EndPlainText => {
                unreachable!("add_item() should not be called for this kind of statement")
            }
        }
    }

    pub(crate) fn to_tokens<'b: 'a>(&self, state: &mut State<'b>) -> BuiltTokens {
        macro_rules! unexpected {
            ($tag:literal) => {{
                let span = self.source.span_token();
                (
                    quote_spanned! {span=> compile_error!(concat!("Unexpected '", $tag, "' statement")); },
                    EstimatedLength::new(0),
                )
            }};
        }

        state.local_variables.push_stack();

        let tokens = match &self.kind {
            StatementKind::DefaultEscaper(default_escaper) => {
                default_escaper.to_tokens_with_mut_state(state)
            }
            StatementKind::Extends(statement) => {
                if state.has_content {
                    let span = self.source.span_token();
                    (
                        quote_spanned! {span=> compile_error!("Unexpected 'extends' statement after content already present in template"); },
                        EstimatedLength::new(0),
                    )
                } else {
                    statement.to_tokens_with_mut_state(state)
                }
            }
            StatementKind::Block(block) => block.to_tokens_with_mut_state(state),
            StatementKind::Parent => unexpected!("parent"),
            StatementKind::EndBlock(_) => unexpected!("endblock"),
            StatementKind::Include(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::If(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::ElseIf(_) => unexpected!("elseif"),
            StatementKind::Else => unexpected!("else"),
            StatementKind::EndIf => unexpected!("endif"),
            StatementKind::For(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::Continue(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::Break(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::EndFor => unexpected!("endfor"),
            StatementKind::Match(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::Case(_) => unexpected!("case"),
            StatementKind::EndMatch => unexpected!("endmatch"),
            StatementKind::Filter(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::EndFilter => unexpected!("endfilter"),
            StatementKind::PlainText(statement) => statement.to_tokens_with_mut_state(state),
            StatementKind::EndPlainText => unexpected!("endplaintext"),
            StatementKind::Let(statement) => statement.to_tokens_with_mut_state(state),
        };

        state.local_variables.pop_stack();

        tokens
    }
}

impl<'a> From<Statement<'a>> for Item<'a> {
    fn from(statement: Statement<'a>) -> Self {
        Item::Statement(statement)
    }
}

pub(in crate::template::parser) fn statement(open_tag_source: Source) -> StatementParser {
    StatementParser { open_tag_source }
}
pub(in crate::template::parser) struct StatementParser<'a> {
    open_tag_source: Source<'a>,
}

impl<'a> Parser<'a> for StatementParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = ();
    type Output = (Item<'a>, Option<Item<'a>>);

    fn parse(&self, tokens: TokenSlice<'a>) -> Res<'a, Self::Output> {
        // Parse statements
        let (tokens, mut statement): (TokenSlice<'a>, Statement<'a>) = cut(
            "Expected one of: default_escaper_group, replace_escaper_group, extends, block, \
             parent, endblock, include, if, elseif, else, endif, for, continue, break, endfor, \
             match, case, endmatch, let",
            alt((
                into(escaper::parse_default_escaper_group()),
                into(extends::parse_extends()),
                into(include::parse_include()),
                into(block::parse_block()),
                into(block::parse_parent()),
                into(block::parse_endblock()),
                into(r#if::parse_if()),
                into(r#if::parse_elseif()),
                into(r#if::parse_else()),
                into(r#if::parse_endif()),
                into(r#for::parse_for()),
                into(r#for::Continue::parser()),
                into(r#for::Break::parser()),
                into(r#for::parse_endfor()),
                into(r#match::Match::parser()),
                into(r#match::Case::parser()),
                into(r#match::Match::parse_end()),
                into(FilterBlock::parser()),
                into(FilterBlock::end_parser()),
                into(PlainText::parser()),
                into(PlainText::end_parser()),
                // `let` and `set` are both checked for in the same parser.
                // If `let` is found to be popular enough
                // to justify checking for it sooner,
                // it may be worth separating `set` into its own parser
                // to reduce the number of failed checks
                // since `set` is geared toward aiding migration.
                into(Let::parser()),
            )),
        )
        .parse(tokens)?;

        // Parse the closing tag and any trailing whitespace
        let (tokens, (mut trailing_whitespace, close_tag)) =
            tag_end(TagKind::Statement).parse(tokens)?;

        statement.wrap_source(self.open_tag_source.clone(), &close_tag);

        let mut tokens = tokens;
        if !statement.is_ended(tokens.is_empty()) {
            // Append trailing whitespace
            if let Some(trailing_whitespace) = trailing_whitespace {
                statement.add_item(trailing_whitespace);
            }
            trailing_whitespace = None;

            loop {
                if tokens.is_empty() {
                    return Ok(eof(tokens, statement, trailing_whitespace));
                }

                let (new_tokens, items) = statement_item(tokens)?;
                tokens = new_tokens;

                for item in items {
                    if statement.is_ended(false) {
                        match item {
                            Item::Whitespace(_) | Item::CompileError { .. } => {
                                trailing_whitespace = Some(item);
                                continue;
                            }
                            _ => statement.add_item(Item::CompileError {
                                message: "Internal Oxiplate error. Unexpected item found immediately following end tag. Please open an issue: https://github.com/0b10011/oxiplate/issues/new?title=Unexpected+item+found+immediately+following+end+tag".to_string(),
                                error_source: item.source().clone(),
                                consumed_source: item.source().clone(),
                            }),
                        }
                    }

                    statement.add_item(item);
                }

                let is_eof = tokens.is_empty();
                #[cfg(not(feature = "_unreachable"))]
                if statement.is_ended(is_eof) {
                    break;
                }
                #[cfg(feature = "_unreachable")]
                if is_eof {
                    break;
                }
            }
        }

        // Return the statement and trailing whitespace
        Ok((tokens, (statement.into(), trailing_whitespace)))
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

fn statement_item(tokens: TokenSlice) -> Result<(TokenSlice, Vec<Item>), Error> {
    cut("Failed to parse contents of statement", parse_item()).parse(tokens)
}

fn eof<'a>(
    tokens: TokenSlice<'a>,
    mut statement: Statement<'a>,
    trailing_whitespace: Option<Item<'a>>,
) -> (TokenSlice<'a>, (Item<'a>, Option<Item<'a>>)) {
    macro_rules! context_message {
        ($lit:literal) => {
            concat!(
                r#"""#,
                $lit,
                r#"" statement is never closed (unexpected end of template)"#
            )
        };
    }
    let context_message = match statement.kind {
        StatementKind::Block(_) => context_message!("block"),
        StatementKind::If(_) => context_message!("if"),
        StatementKind::For(_) => context_message!("for"),
        StatementKind::Match(_) => context_message!("match"),
        StatementKind::Filter(_) => context_message!("filter"),
        StatementKind::PlainText(_) => context_message!("plaintext"),
        StatementKind::DefaultEscaper(_)
        | StatementKind::Extends(_)
        | StatementKind::Parent
        | StatementKind::EndBlock(_)
        | StatementKind::Include(_)
        | StatementKind::ElseIf(_)
        | StatementKind::Else
        | StatementKind::EndIf
        | StatementKind::Continue(_)
        | StatementKind::Break(_)
        | StatementKind::EndFor
        | StatementKind::Case(_)
        | StatementKind::EndMatch
        | StatementKind::EndFilter
        | StatementKind::EndPlainText
        | StatementKind::Let(_) => {
            unreachable!("These blocks should never fail to be closed because of EOF")
        }
    };
    statement.add_item(Item::CompileError {
        message: context_message.to_string(),
        error_source: statement.source().clone(),
        consumed_source: tokens.eof().source().clone(),
    });

    (tokens, (statement.into(), trailing_whitespace))
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::parser::statement::r#match::Case;
    use crate::template::parser::r#static::Static;
    use crate::tokenizer::{BufferedSource, Eof};
    use crate::{EstimatedLength, State};

    macro_rules! unexpected_statement_for_to_tokens {
        ($function_name:ident, $tag:literal, $tag_name:literal, $kind:ident) => {
            #[test]
            fn $function_name() {
                test_source!(source = $tag);
                let (tokens, length) = Statement {
                    source,
                    kind: StatementKind::$kind,
                }
                .to_tokens(&mut State::new_for_test());

                assert_eq!(
                    length,
                    EstimatedLength::new(0),
                    "Length should be 0 due to compile error"
                );
                assert_eq!(
                    format!("{tokens}"),
                    concat!(
                        r#"compile_error ! (concat ! ("Unexpected '" , ""#,
                        $tag_name,
                        r#"" , "' statement")) ;"#
                    ),
                    "`{}` should result in a compile error",
                    $tag,
                );
            }
        };
    }

    unexpected_statement_for_to_tokens!(parent_to_tokens, "{% parent %}", "parent", Parent);
    unexpected_statement_for_to_tokens!(endfor_to_tokens, "{% endfor %}", "endfor", EndFor);
    unexpected_statement_for_to_tokens!(endmatch_to_tokens, "{% endmatch %}", "endmatch", EndMatch);

    #[test]
    fn case_to_tokens() {
        test_source!(source = "{% case 19 %}");
        test_source!(integer_source = "19");
        let (tokens, length) = Statement {
            source,
            kind: StatementKind::Case(Case::new_for_test(&integer_source)),
        }
        .to_tokens(&mut State::new_for_test());

        assert_eq!(
            length,
            EstimatedLength::new(0),
            "Length should be 0 due to compile error"
        );
        assert_eq!(
            format!("{tokens}"),
            r#"compile_error ! (concat ! ("Unexpected '" , "case" , "' statement")) ;"#,
            "`{}` should result in a compile error",
            "{% case %}",
        );
    }

    #[test]
    fn endblock_to_tokens() {
        test_source!(source = "{% endblock %}");
        let (tokens, length) = Statement {
            source,
            kind: StatementKind::EndBlock(None),
        }
        .to_tokens(&mut State::new_for_test());

        assert_eq!(
            length,
            EstimatedLength::new(0),
            "Length should be 0 due to compile error"
        );
        assert_eq!(
            format!("{tokens}"),
            r#"compile_error ! (concat ! ("Unexpected '" , "endblock" , "' statement")) ;"#,
            "`{}` should result in a compile error",
            "{% endblock %}",
        );
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: add_item() should not be called \
                      for this kind of statement"]
    fn add_item_on_else() {
        test_source!(source = "{% else %}{# hello world #}");
        let mut buffer: BufferedSource = source.into();

        let _ = buffer.next();
        buffer.next_until(|char| char == '{');
        let source = buffer.consume().unwrap();

        buffer.next_until(|char| char == '}');
        let _ = buffer.next();
        let comment_source = buffer.consume().unwrap();

        Statement {
            source,
            kind: StatementKind::Else,
        }
        .add_item(Item::Comment(comment_source))
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: These blocks should never fail to \
                      be closed because of EOF"]
    fn eof_on_else() {
        test_source!(source = "");

        let _ = eof(
            TokenSlice::new(&[], &Eof::for_test(source.clone())),
            Statement {
                source,
                kind: StatementKind::Else,
            },
            None,
        );
    }

    #[test]
    fn add_3_whitespace_on_plaintext() {
        test_source!(source = "{% plaintext %} a b {% endplaintext %}");
        let mut buffer: BufferedSource = source.into();

        let _ = buffer.next_until(|char| char == '}');
        let _ = buffer.next();
        let open_tag = buffer.consume().unwrap();

        let _ = buffer.next();
        let space_1 = buffer.consume().unwrap();

        let _ = buffer.next();
        let a = buffer.consume().unwrap();

        let _ = buffer.next();
        let space_2 = buffer.consume().unwrap();

        let _ = buffer.next();
        let b = buffer.consume().unwrap();

        let _ = buffer.next();
        let space_3 = buffer.consume().unwrap();

        let _ = buffer.next_until(|char| char == '}');
        let _ = buffer.next();
        let end_tag = buffer.consume().unwrap();

        let mut plaintext = Statement {
            source: open_tag,
            kind: PlainText::new_for_test().into(),
        };

        plaintext.add_item(Item::Whitespace(Static(space_1.as_str(), space_1)));
        assert!(!plaintext.is_ended(false));

        plaintext.add_item(Item::Static(Static(a.as_str(), a), StaticType::Text));
        assert!(!plaintext.is_ended(false));

        // Intentionally `Item::Whitespace` instead of `Item::Static`
        // for test coverage.
        plaintext.add_item(Item::Whitespace(Static(space_2.as_str(), space_2)));
        assert!(!plaintext.is_ended(false));

        plaintext.add_item(Item::Static(Static(b.as_str(), b), StaticType::Text));
        assert!(!plaintext.is_ended(false));

        // Intentionally empty whitespace for test coverage.
        plaintext.add_item(Item::Whitespace(Static("", space_3)));
        assert!(!plaintext.is_ended(false));

        plaintext.add_item(Item::Statement(Statement {
            source: end_tag,
            kind: StatementKind::EndPlainText,
        }));
        assert!(plaintext.is_ended(false));

        let (tokens, _estimated_length) = plaintext.to_tokens(&mut State::new_for_test());
        assert_eq!(
            format!("{}", tokens),
            format!(
                "{}",
                quote! {
                    oxiplate_formatter.write_str(concat!(" ", "a b"))?;
                }
            )
        );
    }
}
