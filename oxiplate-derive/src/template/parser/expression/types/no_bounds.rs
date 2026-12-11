use super::Type;
use super::array::ArrayType;
use super::impl_trait::impl_trait_one_bound::ImplTraitTypeOneBound;
use super::inferred::InferredType;
use super::never::Never;
use super::parenthesized::ParenthesizedType;
use super::pointer::raw_pointer::RawPointerType;
use super::pointer::reference::ReferenceType;
use super::slice::SliceType;
use super::trait_object::trait_object_one_bound::TraitObjectTypeOneBound;
use super::tuple::TupleType;
use crate::template::parser::expression::paths::path::TypePath;
use crate::template::parser::expression::paths::qualified_path_in::QualifiedPathInType;
use crate::template::parser::prelude::*;

/// See: <https://doc.rust-lang.org/reference/types.html#railroad-TypeNoBounds>
#[derive(Debug)]
pub(in crate::template::parser) enum TypeNoBounds<'a> {
    /// See: <https://doc.rust-lang.org/reference/types.html#railroad-ParenthesizedType>
    Parenthesized(ParenthesizedType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/impl-trait.html#railroad-ImplTraitTypeOneBound>
    ImplTraitOneBound(ImplTraitTypeOneBound<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/trait-object.html#railroad-TraitObjectTypeOneBound>
    TraitObjectOneBound(TraitObjectTypeOneBound<'a>),

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-TypePath>
    Path(TypePath<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/tuple.html#railroad-TupleType>
    Tuple(TupleType<'a>),

    /// `!`
    /// See: <https://doc.rust-lang.org/reference/types/never.html#railroad-NeverType>
    Never(Never<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/pointer.html#railroad-RawPointerType>
    RawPointer(RawPointerType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/pointer.html#railroad-ReferenceType>
    Reference(ReferenceType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/array.html#railroad-ArrayType>
    Array(ArrayType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/slice.html#railroad-SliceType>
    Slice(SliceType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/inferred.html#railroad-InferredType>
    Inferred(InferredType<'a>),

    /// See: <https://doc.rust-lang.org/reference/paths.html#railroad-QualifiedPathInType>
    QualifiedPathIn(QualifiedPathInType<'a>),

    /// See: <https://doc.rust-lang.org/reference/types/function-pointer.html#railroad-BareFunctionType>
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "`TypeNoBounds::BareFunction` isn't currently supported"
        )
    )]
    BareFunction,

    /// See: <https://doc.rust-lang.org/reference/macros.html#railroad-MacroInvocation>
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "`TypeNoBounds::MacroInvocation` isn't currently supported"
        )
    )]
    MacroInvocation,
}

impl<'a> TypeNoBounds<'a> {
    /// See: <https://doc.rust-lang.org/reference/types.html#railroad-TypeNoBounds>
    pub(in crate::template::parser) fn parser() -> TypeNoBoundsParser<'a> {
        TypeNoBoundsParser {
            phantom_data: PhantomData,
        }
    }

    pub(in crate::template::parser) fn source(&self) -> Source<'a> {
        match self {
            Self::Parenthesized(parenthesized) => parenthesized.source().clone(),
            Self::ImplTraitOneBound(impl_trait_one_bound) => impl_trait_one_bound.source(),
            Self::TraitObjectOneBound(trait_object_type_one_bound) => {
                trait_object_type_one_bound.source()
            }
            Self::Path(type_path) => type_path.source().clone(),
            Self::Tuple(tuple_type) => tuple_type.source().clone(),
            Self::Never(never) => never.source().clone(),
            Self::RawPointer(raw_pointer) => raw_pointer.source(),
            Self::Reference(reference) => reference.source(),
            Self::Array(array) => array.source().to_owned(),
            Self::Slice(slice) => slice.source().to_owned(),
            Self::Inferred(inferred) => inferred.source().to_owned(),
            Self::QualifiedPathIn(qualified_path) => qualified_path.source(),
            Self::BareFunction => {
                unreachable!("`TypeNoBounds::BareFunction` isn't currently supported")
            }
            Self::MacroInvocation => {
                unreachable!("`TypeNoBounds::MacroInvocation` isn't currently supported")
            }
        }
    }
}

impl<'a> ToTokensWithState<'a> for TypeNoBounds<'a> {
    fn to_tokens_with_state(&self, state: &State<'a>) -> BuiltTokens {
        match self {
            Self::Parenthesized(parenthesized) => parenthesized.to_tokens_with_state(state),
            Self::ImplTraitOneBound(impl_trait_one_bound) => {
                impl_trait_one_bound.to_tokens_with_state(state)
            }
            Self::TraitObjectOneBound(trait_object_type_one_bound) => {
                trait_object_type_one_bound.to_tokens_with_state(state)
            }
            Self::Path(path) => path.to_tokens_with_state(state),
            Self::Tuple(tuple_type) => tuple_type.to_tokens_with_state(state),
            Self::Never(never) => never.to_tokens_with_state(state),
            Self::RawPointer(raw_pointer) => raw_pointer.to_tokens_with_state(state),
            Self::Reference(reference) => reference.to_tokens_with_state(state),
            Self::Array(array) => array.to_tokens_with_state(state),
            Self::Slice(slice) => slice.to_tokens_with_state(state),
            Self::Inferred(inferred) => inferred.to_tokens_with_state(state),
            Self::QualifiedPathIn(qualified_path) => qualified_path.to_tokens_with_state(state),
            Self::BareFunction => {
                unreachable!("`TypeNoBounds::BareFunction` isn't currently supported")
            }
            Self::MacroInvocation => {
                unreachable!("`TypeNoBounds::MacroInvocation` isn't currently supported")
            }
        }
    }
}

impl<'a> From<TypeNoBounds<'a>> for Type<'a> {
    fn from(value: TypeNoBounds<'a>) -> Self {
        Self::NoBounds(value)
    }
}

/// See: <https://doc.rust-lang.org/reference/types.html#railroad-TypeNoBounds>
pub(in crate::template::parser) struct TypeNoBoundsParser<'a> {
    phantom_data: PhantomData<&'a ()>,
}

impl<'a> Parser<'a> for TypeNoBoundsParser<'a> {
    type TokenKind = TokenKind;
    type IntermediateOutput = Self::Output;
    type Output = TypeNoBounds<'a>;

    /// See: <https://doc.rust-lang.org/reference/types.html#railroad-TypeNoBounds>
    #[inline]
    fn parser(
        &self,
    ) -> impl Parser<'a, TokenKind = Self::TokenKind, Output = Self::IntermediateOutput> {
        alt((
            into(InferredType::parser()),
            into(TupleType::parser()),
            into(ParenthesizedType::parser()),
            into(ImplTraitTypeOneBound::parser()),
            into(TraitObjectTypeOneBound::parser()),
            into(TypePath::parser()),
            into(Never::parser()),
            into(RawPointerType::parser()),
            into(ReferenceType::parser()),
            into(ArrayType::parser()),
            into(SliceType::parser()),
            into(QualifiedPathInType::parser()),
        ))
    }

    #[inline]
    fn convert(&self, value: Self::IntermediateOutput) -> Result<Self::Output, Error<'a>> {
        Ok(value)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use crate::source::test_source;
    use crate::template::parser::expression::Identifier;
    use crate::template::parser::expression::path::PathIdentSegment;
    use crate::template::parser::expression::paths::path_segment::TypePathSegment;
    use crate::tokenizer::BufferedSource;

    /// `TypePath` ends up being parsed by the `TraitObjectTypeOneBound` parser,
    /// but `TypePath` can't be parsed before it
    /// because `dyn` is tokenized as an identifier
    /// and therefore would short-circuit in some cases
    /// as a path instead of a keyword.
    #[test]
    fn type_path() {
        test_source!(source = "Foo::Bar");
        let mut buffer: BufferedSource = source.clone().into();

        let foo = buffer.consume_until(|char| char == ':').unwrap();
        let separator = buffer.consume_while(|char| char == ':').unwrap();
        let bar = buffer.consume_until(|_| false).unwrap();

        let type_no_bounds: TypeNoBounds = TypePath::new_for_test(
            None,
            Box::new(TypePathSegment::new_for_test(
                PathIdentSegment::Identifier(Identifier::new_for_test(&foo)),
                None,
            )),
            vec![(
                separator,
                TypePathSegment::new_for_test(
                    PathIdentSegment::Identifier(Identifier::new_for_test(&bar)),
                    None,
                ),
            )],
        )
        .into();

        let actual_source = type_no_bounds.source();
        let actual_tokens = type_no_bounds.to_tokens_with_state(&State::new_for_test());

        assert_eq!(actual_source.as_str(), source.as_str());
        assert_eq!(
            format!("{:?}", actual_tokens.0),
            format!("{:?}", quote! { Foo::Bar })
        );
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: `TypeNoBounds::BareFunction` isn't \
                      currently supported"]
    fn tokens_bare_function() {
        let _ = TypeNoBounds::BareFunction.to_tokens_with_state(&State::new_for_test());
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: `TypeNoBounds::MacroInvocation` \
                      isn't currently supported"]
    fn tokens_macro_invocation() {
        let _ = TypeNoBounds::MacroInvocation.to_tokens_with_state(&State::new_for_test());
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: `TypeNoBounds::BareFunction` isn't \
                      currently supported"]
    fn source_bare_function() {
        let _ = TypeNoBounds::BareFunction.source();
    }

    #[test]
    #[should_panic = "internal error: entered unreachable code: `TypeNoBounds::MacroInvocation` \
                      isn't currently supported"]
    fn source_macro_invocation() {
        let _ = TypeNoBounds::MacroInvocation.source();
    }
}
