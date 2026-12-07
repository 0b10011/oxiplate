#![no_std]

extern crate alloc;

mod blocks;
mod comment;
mod expressions;
mod external;
mod r#for;
mod format_injection;
mod generics;
mod r#if;
mod include;
mod inline;
mod r#let;
mod r#match;
mod no_implicit_prelude;
mod overridden_core;
mod plaintext;
mod recursion;
mod string_continuation;
mod unicode;
mod whitespace;
