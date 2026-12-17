mod alt;
mod context;
mod cut;
mod fail;
mod ignore_all_errors;
mod ignore_recoverable_errors;
mod into;
mod many0;
mod many1;
mod none;
mod parse_all;
mod some;
mod take;

use std::fmt::Debug;
use std::marker::PhantomData;

pub(crate) use alt::alt;
pub(crate) use context::context;
pub(crate) use cut::cut;
#[allow(unused)]
pub(crate) use fail::fail;
pub(crate) use ignore_all_errors::ignore_all_errors;
#[allow(unused)]
pub(crate) use ignore_recoverable_errors::ignore_recoverable_errors;
pub(crate) use into::into;
pub(crate) use many0::many0;
pub(crate) use many1::many1;
pub(crate) use none::none;
pub(crate) use parse_all::parse_all;
pub(crate) use some::some;
pub(crate) use take::take;

use crate::Source;
use crate::tokenizer::{TokenSlice, UnexpectedTokenError};

pub(crate) type Res<'a, K, S> = Result<(TokenSlice<'a, K>, S), Error<'a>>;

pub(crate) mod prelude {
    pub(crate) use super::{
        Error, Parser, alt, context, cut, fail, ignore_all_errors, ignore_recoverable_errors, into,
        many0, many1, none, parse_all, some, take,
    };
}

#[derive(Debug)]
pub(crate) enum Error<'a> {
    Recoverable {
        message: String,
        source: Source<'a>,
        #[allow(dead_code)]
        previous_error: Option<Box<Self>>,
        is_eof: bool,
    },
    Unrecoverable {
        message: String,
        source: Source<'a>,
        #[allow(dead_code)]
        previous_error: Option<Box<Self>>,
        is_eof: bool,
    },
    Multiple(Vec<Self>),
}

impl<'a> Error<'a> {
    #[cfg_attr(not(feature = "config"), expect(dead_code))]
    pub fn recoverable(message: String, source: Source<'a>) -> Self {
        Self::Recoverable {
            message,
            source,
            previous_error: None,
            is_eof: false,
        }
    }

    #[cfg_attr(not(feature = "config"), expect(dead_code))]
    pub fn unrecoverable(message: String, source: Source<'a>) -> Self {
        Self::Unrecoverable {
            message,
            source,
            previous_error: None,
            is_eof: false,
        }
    }

    pub fn is_recoverable(&self) -> bool {
        match self {
            Self::Recoverable { .. } => true,
            Self::Unrecoverable { .. } => false,
            Self::Multiple(errors) => {
                for error in errors {
                    if !error.is_recoverable() {
                        return false;
                    }
                }

                true
            }
        }
    }
}

impl<'a> From<UnexpectedTokenError<'a>> for Error<'a> {
    fn from(value: UnexpectedTokenError<'a>) -> Self {
        let is_eof = value.is_eof();
        if is_eof {
            Self::Recoverable {
                message: value.message().to_string(),
                source: value.source().clone(),
                previous_error: None,
                is_eof,
            }
        } else {
            Self::Unrecoverable {
                message: value.message().to_string(),
                source: value.source().clone(),
                previous_error: None,
                is_eof,
            }
        }
    }
}

/// Parser for [`TokenSlice`].
/// [`Self::parse()`] should be the only method called externally.
///
/// If a single parser cannot describe the required parsing,
/// [`Self::parse()`] may need to be implemented directly.
/// 
/// Example:
/// 
/// ```rust,ignore
/// use crate::template::parser::prelude::*;
/// use crate::template::tokenizer::Token;
///
/// impl<'a> Parser<'a> for FullRangeParser<'a> {
///     type TokenKind = TokenKind;
///     type IntermediateOutput = &'a Token<'a>;
///     type Output = FullRange<'a>;
///
///     #[inline]
///     fn parser(
///         &self,
///     ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
///         take(TokenKind::RangeExclusive)
///     }
///
///     #[inline]
///     fn convert(&self, token: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
///         Ok(FullRange {
///             source: token.source().clone(),
///         })
///     }
/// }
/// ```
pub(crate) trait Parser<'a>
where
    <Self as Parser<'a>>::TokenKind: Debug + PartialEq + Eq,
{
    type TokenKind;
    type IntermediateOutput;
    type Output;

    /// Attempt to parse a [`TokenSlice`]
    /// into the expected [`Self::Output`].
    /// 
    /// Most implementations only need to implement
    /// [`Self::parser()`] and [`Self::convert()`].
    /// 
    /// Example:
    /// 
    /// ```rust,ignore
    /// # use crate::template::parser::prelude::*;
    /// # use crate::template::tokenizer::Token;
    /// #
    /// # impl<'a> Parser<'a> for FullRangeParser<'a> {
    /// #     type TokenKind = TokenKind;
    /// #     type IntermediateOutput = &'a Token<'a>;
    /// #     type Output = FullRange<'a>;
    /// #
    /// fn parse(
    ///     &self,
    ///     tokens: TokenSlice<'a, Self::TokenKind>,
    /// ) -> Res<'a, Self::TokenKind, Self::Output> {
    ///     let (tokens, value) = take(TokenKind::Ampersand).parse(tokens)?;
    ///
    ///     Ok((tokens, self.convert(value)?))
    /// }
    ///
    /// fn parser(
    ///     &self,
    /// ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
    ///     unimplemented!("Parsing is fully handled by `Self::parse()`")
    ///         as Never<Self::TokenKind, Self::IntermediateOutput>
    /// }
    ///
    /// fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
    ///     unimplemented!("Parsing is fully handled by `Self::parse()`");
    /// }
    /// # }
    /// ```
    #[must_use]
    fn parse(
        &self,
        tokens: TokenSlice<'a, Self::TokenKind>,
    ) -> Res<'a, Self::TokenKind, Self::Output> {
        let (tokens, value) = self.parser().parse(tokens)?;

        Ok((tokens, self.convert(value)?))
    }

    /// Only intended to be called from [`Self::parse`].
    /// Parser to use to parse a [`TokenSlice`].
    /// [`Self::convert()`] handles any logic
    /// like building the final [`Self::Output`]
    /// and merging [`Source`] items together.
    /// 
    /// See [`Parser`] for example.
    ///
    /// If a single parser cannot fully describe the parsing required,
    /// use [`Self::parse()`] instead.
    #[must_use]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>;

    /// Only intended to be called from [`Self::parse`].
    /// Convert [`Self::IntermediateOutput`] from [`Self::parser()`] to [`Self::Output`].
    /// 
    /// See [`Parser`] for example.
    ///
    /// If a single parser cannot fully describe the parsing required,
    /// use [`Self::parse()`] instead.
    #[must_use]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>>;
}

impl<'a, K, F> Parser<'a> for &F
where
    K: Debug + PartialEq + Eq + 'a,
    F: Parser<'a, TokenKind = K>,
{
    type TokenKind = K;
    type IntermediateOutput = <F as Parser<'a>>::IntermediateOutput;
    type Output = <F as Parser<'a>>::Output;

    fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        <F as Parser>::parse(self, tokens)
    }

    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        <F as Parser>::parser(self)
    }

    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        <F as Parser>::convert(self, value)
    }
}

/// Implements `Parser` for `(P0, P1)`, `(P0, P1, P2)`, etc
/// until an implementation has been built for all provided members.
macro_rules! tuple {
    // Add missing trailing comma
    ($id1:tt $var1:ident $generic1:ident, $id2:tt $var2:ident $generic2:ident) => {
        tuple!($id1 $var1 $generic1, $id2 $var2 $generic2, );
    };

    // Split first two out to implement for two members
    ($id1:tt $var1:ident $generic1:ident, $id2:tt $var2:ident $generic2:ident, $($id:tt $var:ident $generic:ident),*) => {
        tuple!(impl $id1 $var1 $generic1, $id2 $var2 $generic2 | $($id $var $generic,)*);
    };

    // Implement for first group, move over one member, and repeat
    (impl $($id1:tt $var1:ident $generic1:ident),+ | $id2:tt $var2:ident $generic2:ident, $($id:tt $var:ident $generic:ident,)+) => {
        // Implement for tokens before the `|`
        tuple!(impl $($id1 $var1 $generic1),+);

        // Move tokens for the first member after the `|` to before the `|`
        // to implement for three-plus members (recursive)
        tuple!(impl $($id1 $var1 $generic1,)+ $id2 $var2 $generic2 | $($id $var $generic,)+);
    };

    // Implement for the provided members
    (impl $($id:tt $var:ident $generic:ident),+) => {
        impl<'a, K, $($generic),+> Parser<'a> for ($($generic,)+)
        where
            K: Debug + PartialEq + Eq + 'a,
            $($generic: Parser<'a, TokenKind = K>),+
        {
            type TokenKind = K;
            type IntermediateOutput = ();
            type Output = ($(<$generic as Parser<'a>>::Output,)+);

            #[inline]
            fn parse(&self, tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output>
            {
                $(let (tokens, $var) = self.$id.parse(tokens)?;)+

                Ok((tokens, ($($var,)+)))
            }

            fn parser(&self) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>
            {
                unimplemented!("Parsing is fully handled by `Self::parse()`")
                    as Never<Self::TokenKind, Self::IntermediateOutput>
            }

            fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
                unimplemented!("Parsing is fully handled by `Self::parse()`")
            }
        }
    };

    // Handle final two groups.
    // The final group panics to give an easier to understand error message
    // when attempting to add another item to the tuple.
    (impl $($id1:tt $var1:ident $generic1:ident),+ | $id2:tt $var2:ident $generic2:ident, ) => {
        // Implement for tokens before the `|`
        tuple!(impl $($id1 $var1 $generic1),+);

        // Implement for all tokens
        impl<'a, K, $($generic1,)+ $generic2> Parser<'a> for ($($generic1,)+ $generic2)
        where
            K: Debug + PartialEq + Eq + 'a,
            $($generic1: Parser<'a, TokenKind = K>,)+
            $generic2: Parser<'a, TokenKind = K>
        {
            type TokenKind = K;
            type IntermediateOutput = ();
            type Output = ($(<$generic1 as Parser<'a>>::Output,)+ <$generic2 as Parser<'a>>::Output);

            #[inline]
            fn parse(&self, _tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output>
            {
                unimplemented!(
                    "Attempting to use a tuple with {} values for parsing, but only {} values are currently supported. Consider adding additional member tokens to the `tuple!()` invocation, or reducing the number of items in the tuple.",
                    $id2 + 1,
                    $id2
                );
            }

            fn parser(&self) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput>
            {
                unimplemented!("Parsing is fully handled by `Self::parse()`")
                    as Never<Self::TokenKind, Self::IntermediateOutput>
            }

            fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
                unimplemented!("Parsing is fully handled by `Self::parse()`")
            }
        }
    };
}

tuple!(
    0 p0 P0, 1 p1 P1, 2 p2 P2, 3 p3 P3, 4 p4 P4,
    5 p5 P5, 6 p6 P6, 7 p7 P7, 8 p8 P8, 9 p9 P9
);

/// Parser only meant to be used
/// for casting `unimplemented!()` panics into `impl Parser`.
///
/// Example:
///
/// ```rust,ignore
/// # use crate::template::parser::prelude::*;
/// # use crate::template::tokenizer::Token;
/// #
/// # impl<'a> Parser<'a> for FullRangeParser<'a> {
/// #     type TokenKind = TokenKind;
/// #     type IntermediateOutput = &'a Token<'a>;
/// #     type Output = ();
/// #
/// fn parser(
///     &self,
/// ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
///     unimplemented!("Parsing is fully handled by `Self::parse()`")
///         as Never<Self::TokenKind, Self::IntermediateOutput>
/// }
/// #
/// #     fn convert(&self, token: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
/// #         Ok(())
/// #     }
/// # }
/// ```
pub(crate) struct Never<K, O> {
    phantom_data: PhantomData<(K, O)>,
}

impl<'a, K, O> Parser<'a> for Never<K, O>
where
    K: Debug + PartialEq + Eq + 'a,
{
    type TokenKind = K;
    type IntermediateOutput = ();
    type Output = O;

    fn parse(&self, _tokens: TokenSlice<'a, K>) -> Res<'a, K, Self::Output> {
        unimplemented!("`Never::parse()` should never be called");
    }

    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        unimplemented!("Parsing is fully handled by `Self::parse()`")
            as Never<Self::TokenKind, Self::IntermediateOutput>
    }

    fn convert(&self, _value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        unimplemented!("Parsing is fully handled by `Self::parse()`");
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::TokenKind;
    use crate::tokenizer::{Eof, TokenSlice};

    #[test]
    #[should_panic = "Attempting to use a tuple with 10 values for parsing, but only 9 values are \
                      currently supported. Consider adding additional member tokens to the \
                      `tuple!()` invocation, or reducing the number of items in the tuple."]
    fn max_tuple_values() {
        test_source!(source = "Hello world");

        (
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
        )
            .parse(TokenSlice::new(&[], &Eof::for_test(source)))
            .unwrap();
    }

    #[test]
    fn multiple_is_recoverable() {
        test_source!(source = "");

        let error = Error::Multiple(vec![
            Error::Recoverable {
                message: "Recoverable!".to_owned(),
                source: source.clone(),
                previous_error: None,
                is_eof: false,
            },
            Error::Recoverable {
                message: "Recoverable!".to_owned(),
                source: source.clone(),
                previous_error: None,
                is_eof: false,
            },
            Error::Unrecoverable {
                message: "Unrecoverable!".to_owned(),
                source: source.clone(),
                previous_error: None,
                is_eof: false,
            },
        ]);

        assert_eq!(false, error.is_recoverable());
    }
}
