#![no_std]
#![doc(issue_tracker_base_url = "https://github.com/0b10011/oxiplate/issues/")]
#![doc(test(no_crate_inject))]
#![doc(test(attr(deny(warnings))))]
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use oxiplate_traits::Render;

#[cfg(feature = "axum_core_0_5")]
mod axum;

/// Wrapper around an Oxiplate template that implements [`Render`].
pub struct Template<T>(T)
where
    T: Render;

impl<T> Render for Template<T>
where
    T: Render,
{
    const ESTIMATED_LENGTH: usize = <T as Render>::ESTIMATED_LENGTH;

    #[inline]
    fn render_into<W: core::fmt::Write>(&self, writer: &mut W) -> core::fmt::Result {
        self.0.render_into(writer)
    }

    #[inline]
    fn content_type(&self) -> &'static str {
        self.0.content_type()
    }
}

impl<T> From<T> for Template<T>
where
    T: Render,
{
    #[inline]
    fn from(value: T) -> Self {
        Self(value)
    }
}
