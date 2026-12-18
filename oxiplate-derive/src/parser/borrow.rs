use std::fmt::Debug;
use std::marker::PhantomData;

use super::{Parser, Res, TokenSlice};

/// Builds an owned parser
/// that wraps a borrowed parser
/// and calls it properly.
///
/// ```rust,ignore
/// let (tokens, token) = borrow(&self.parser).parse(tokens)?;
/// ```
pub(crate) fn borrow<'a: 'b, 'b, K, P>(parser: &'b P) -> Borrow<'a, 'b, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    Borrow {
        parser,
        phantom_data: PhantomData,
    }
}

pub(crate) struct Borrow<'a: 'b, 'b, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    parser: &'b P,
    phantom_data: PhantomData<&'a K>,
}

impl<'a: 'b, 'b, K, P> Parser<'a> for Borrow<'a, 'b, K, P>
where
    K: Debug + PartialEq + Eq,
    P: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type Output = <P as Parser<'a>>::Output;

    #[inline]
    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        <P as Parser<'a>>::parse(self.parser, tokens)
    }
}
