//! SVG generation and validation

//! SVG representation and validation boundaries.
//!
//! This module establishes the basic SVG document representation.
//! Parsing, validation and rendering are implemented separately.

/// An SVG document represented as UTF-8 text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgDocument {
    source: String,
}

impl SvgDocument {
    /// Creates an SVG document from its source text.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
        }
    }

    /// Returns the SVG source text.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Returns the source length in bytes.
    pub fn byte_length(&self) -> usize {
        self.source.len()
    }

    /// Returns whether the document contains no source text.
    pub fn is_empty(&self) -> bool {
        self.source.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_svg_document() {
        let document = SvgDocument::new("<svg></svg>");

        assert_eq!(document.source(), "<svg></svg>");
    }

    #[test]
    fn preserves_svg_source() {
        let source = "<svg viewBox=\"0 0 100 100\"><circle cx=\"50\" cy=\"50\" r=\"20\"/></svg>";

        let document = SvgDocument::new(source);

        assert_eq!(document.source(), source);
    }

    #[test]
    fn reports_byte_length() {
        let document = SvgDocument::new("<svg></svg>");

        assert_eq!(document.byte_length(), 11);
    }

    #[test]
    fn identifies_empty_documents() {
        let document = SvgDocument::new("");

        assert!(document.is_empty());
        assert_eq!(document.byte_length(), 0);
    }

    #[test]
    fn accepts_owned_strings() {
        let source = String::from("<svg></svg>");
        let document = SvgDocument::new(source.clone());

        assert_eq!(document.source(), source);
    }
}
