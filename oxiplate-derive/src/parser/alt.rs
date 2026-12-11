use std::fmt::Debug;

use super::{Error, Parser, Res, TokenSlice, none};

/// Builds a parser that returns the first `Ok()` result
/// from the parsers in the tuple.
///
/// Runs the first parser in the tuple
/// and returns the result if it is `Ok()`,
/// otherwise repeats on each item in the tuple.
/// If only errors are found,
/// returns `Error::Multiple()` with errors
/// from each parser in the tuple.
///
/// ```rust,ignore
/// let (tokens, token) = alt((
///     take(TokenKind::StaticText),
///     take(TokenKind::StaticWhitespace),
/// ))
/// .parse(tokens)?;
/// ```
pub(crate) fn alt<'a, P>(parsers: P) -> Alt<P>
where
    Alt<P>: Parser<'a>,
{
    Alt { parsers }
}

pub(crate) struct Alt<P> {
    parsers: P,
}

/// Implements `Parser` for `Alt<(P0, P1)>`, `Alt<(P0, P1, P2)>`, etc
/// until an implementation has been built for all provided members.
macro_rules! alt {
    // Add missing trailing comma
    ($id1:tt $generic1:ident, $id2:tt $generic2:ident) => {
        alt!($id1 $generic1, $id2 $generic2, );
    };

    // Split first two out to implement for two members
    ($id1:tt $generic1:ident, $id2:tt $generic2:ident, $($id:tt $generic:ident),*) => {
        alt!(impl $id1 $generic1, $id2 $generic2 | $($id $generic,)*);
    };

    // Implement for first group, move over one member, and repeat
    (impl $($id1:tt $generic1:ident),+ | $id2:tt $generic2:ident, $($id:tt $generic:ident,)+) => {
        // Implement for tokens before the `|`
        alt!(impl $($id1 $generic1),+);

        // Move tokens for the first member after the `|` to before the `|`
        // to implement for three-plus members (recursive)
        alt!(impl $($id1 $generic1,)+ $id2 $generic2 | $($id $generic,)+);
    };

    // Implement for the provided members
    (impl $($id:tt $generic:ident),+) => {
        impl<'a, K, O, $($generic),+> Parser<'a> for Alt<($($generic,)+)>
        where
            K: Debug + PartialEq + Eq + 'a,
            $($generic: Parser<'a, TokenKind = K, Output = O>),+
        {
            type TokenKind = K;
            type IntermediateOutput = Option<()>;
            type Output = O;

            #[inline]
            fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
                let mut errors = vec![];
                $(
                    match self.parsers.$id.parse(tokens.clone()) {
                        result @ (Ok(_) | Err(Error::Unrecoverable { .. })) => return result,
                        Err(err) => errors.push(err),
                    }
                )+

                Err(Error::Multiple(errors))
            }

            #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
            fn parser(&self) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>
            {
                none()
            }

            #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
            fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
                Err(Error::Multiple(vec![]))
            }
        }
    };

    // Handle final two groups.
    // The final group panics to give an easier to understand error message
    // when attempting to add another item to `alt()`.
    (impl $($id1:tt $generic1:ident),+ | $id2:tt $generic2:ident, ) => {
        // Implement for tokens before the `|`
        alt!(impl $($id1 $generic1),+);

        // Implement for all tokens
        impl<'a, K, O, $($generic1,)+ $generic2> Parser<'a> for Alt<($($generic1,)+ $generic2)>
        where
            K: Debug + PartialEq + Eq + 'a,
            $($generic1: Parser<'a, TokenKind = K, Output = O>,)+
            $generic2: Parser<'a, TokenKind = K, Output = O>
        {
            type TokenKind = K;
            type IntermediateOutput = Option<()>;
            type Output = O;

            #[inline]
            fn parse(&self, _tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
                unimplemented!(
                    "Attempting to use `alt()` with {} variants, but only {} variants are currently supported. Consider adding additional member tokens to the `alt!()` invocation, or reducing the number of items passed into `alt()`.",
                    $id2 + 1,
                    $id2
                );
            }

            #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
            fn parser(&self) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>
            {
                none()
            }

            #[expect(dead_code, reason = "Parsing is fully handled by `Self::parse()`")]
            fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
                Err(Error::Multiple(vec![]))
            }
        }
    };
}

alt!(
    0 P0, 1 P1, 2 P2, 3 P3, 4 P4, 5 P5, 6 P6, 7 P7, 8 P8, 9 P9,
    10 P10, 11 P11, 12 P12, 13 P13, 14 P14, 15 P15, 16 P16, 17 P17, 18 P18, 19 P19,
    20 P20, 21 P21, 22 P22
);

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #[test]
    #[should_panic = "Attempting to use `alt()` with 23 variants, but only 22 variants are \
                      currently supported. Consider adding additional member tokens to the \
                      `alt!()` invocation, or reducing the number of items passed into `alt()`."]
    fn max_alt_variants() {
        use crate::parser::{Parser as _, take};
        use crate::source::test_source;
        use crate::template::TokenKind;
        use crate::tokenizer::{Eof, TokenSlice};

        test_source!(source = "Hello world");

        super::alt((
            take(TokenKind::Eq),
            take(TokenKind::LessThanOrEqualTo),
            take(TokenKind::LessThan),
            take(TokenKind::GreaterThanOrEqualTo),
            take(TokenKind::GreaterThan),
            take(TokenKind::Plus),
            take(TokenKind::Minus),
            take(TokenKind::Asterisk),
            take(TokenKind::ForwardSlash),
            take(TokenKind::Percent),
            take(TokenKind::Tilde),
            take(TokenKind::Comma),
            take(TokenKind::Ampersand),
            take(TokenKind::Exclamation),
            take(TokenKind::Period),
            take(TokenKind::VerticalBar),
            take(TokenKind::Colon),
            take(TokenKind::Equal),
            take(TokenKind::RangeExclusive),
            take(TokenKind::RangeInclusive),
            take(TokenKind::SelfCurrentModule),
            take(TokenKind::SelfCurrentType),
            take(TokenKind::Semicolon),
        ))
        .parse(TokenSlice::new(&[], &Eof::for_test(source)))
        .unwrap();
    }
}
