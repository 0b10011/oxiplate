use super::Item;
use super::item::tag_end;
use crate::template::parser::prelude::*;
use crate::template::tokenizer::{TagKind, Token};

pub(in crate::template::parser) fn comment(open_tag_source: Source) -> CommentParser {
    CommentParser { open_tag_source }
}
pub(in crate::template::parser) struct CommentParser<'a> {
    open_tag_source: Source<'a>,
}

impl<'a> Parser<'a> for CommentParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = (Vec<&'a Token<'a>>, (Option<Item<'a>>, Source<'a>));
    type Output = (Item<'a>, Option<Item<'a>>);

    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        (many0(take(TokenKind::Comment)), tag_end(TagKind::Comment))
    }

    #[inline]
    fn convert(
        &self,
        (comment_text, (trailing_whitespace, close_tag)): Self::IntermediateOutput,
    ) -> Result<Self::Output, Error<'a>> {
        let mut comment = self.open_tag_source.clone();

        for text in comment_text {
            comment = comment.merge(
                text.source(),
                "Comment text should follow open tag or previous comment text",
            );
        }

        comment = comment.merge(&close_tag, "Close tag expected after comment text");

        Ok((Item::Comment(comment), trailing_whitespace))
    }
}
