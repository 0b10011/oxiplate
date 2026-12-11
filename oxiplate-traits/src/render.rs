extern crate alloc;

use alloc::string::String;
use core::fmt::{self, Error, Write};

/// Optimized render function trait.
pub trait Render {
    /// Estimated output length of the template.
    const ESTIMATED_LENGTH: usize;

    /// Render the template into a string.
    ///
    /// # Errors
    ///
    /// If strings cannot be written to the formatter.
    fn render(&self) -> Result<String, Error> {
        let mut string = String::with_capacity(Self::ESTIMATED_LENGTH);
        self.render_into(&mut string)?;
        Ok(string)
    }

    /// Render the template into a writer.
    ///
    /// # Errors
    ///
    /// If strings cannot be written to the formatter.
    fn render_into<W: Write>(&self, writer: &mut W) -> fmt::Result;

    /// Content type of the rendered template.
    /// May be used web servers in the `Content-Type` header.
    ///
    /// See: <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Type>
    /// See: <https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types>
    /// See: <https://www.iana.org/assignments/media-types>
    ///
    /// Examples:
    /// - `text/plain; charset=utf-8`
    /// - `text/html; charset=utf-8`
    /// - `text/markdown; charset=utf-8`
    /// - `text/javascript; charset=utf-8`
    /// - `application/xml`
    fn content_type(&self) -> &'static str;
}
