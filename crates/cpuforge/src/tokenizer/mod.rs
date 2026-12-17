//! SVG tokenisation and reconstruction.
//!
//! This module defines generic token identifiers and the initial
//! SVG language vocabulary. SVG language tokens remain independent
//! of model-specific token identifiers.

/// Identifies an entry in a tokenizer vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TokenId(u32);

impl TokenId {
    /// Creates a token identifier.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the underlying identifier.
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Identifies a supported SVG graphical element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SvgElementKind {
    Rect,
    Circle,
    Ellipse,
    Line,
    Polygon,
    Path,
    Group,
}

/// Identifies a supported SVG attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SvgAttribute {
    X,
    Y,
    Width,
    Height,
    Cx,
    Cy,
    R,
    Rx,
    Ry,
    X1,
    Y1,
    X2,
    Y2,
    Points,
    D,
    Fill,
    Stroke,
    StrokeWidth,
    Transform,
    ViewBox,
}

/// Represents a token in the SVG language.
#[derive(Debug, Clone, PartialEq)]
pub enum SvgToken {
    /// Begins an SVG document.
    StartSvg,

    /// Ends an SVG document.
    EndSvg,

    /// Begins a supported graphical element.
    StartElement(SvgElementKind),

    /// Ends a graphical element.
    EndElement,

    /// Identifies an element attribute.
    Attribute(SvgAttribute),

    /// Represents a numeric attribute value.
    Number(f64),

    /// Represents a textual attribute value.
    Text(String),

    /// Represents SVG path instructions.
    PathData(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_token_identifier() {
        let token = TokenId::new(42);
        assert_eq!(token.value(), 42);
    }

    #[test]
    fn supports_zero_identifier() {
        let token = TokenId::new(0);
        assert_eq!(token.value(), 0);
    }

    #[test]
    fn supports_maximum_identifier() {
        let token = TokenId::new(u32::MAX);
        assert_eq!(token.value(), u32::MAX);
    }

    #[test]
    fn token_identifiers_can_be_copied() {
        let original = TokenId::new(7);
        let copied = original;
        assert_eq!(original, copied);
    }

    #[test]
    fn token_identifiers_can_be_used_as_hash_keys() {
        use std::collections::HashMap;

        let mut map = HashMap::new();
        map.insert(TokenId::new(1), "first");

        assert_eq!(map.get(&TokenId::new(1)), Some(&"first"));
    }

    #[test]
    fn supports_all_initial_svg_element_kinds() {
        let elements = [
            SvgElementKind::Rect,
            SvgElementKind::Circle,
            SvgElementKind::Ellipse,
            SvgElementKind::Line,
            SvgElementKind::Polygon,
            SvgElementKind::Path,
            SvgElementKind::Group,
        ];

        assert_eq!(elements.len(), 7);
    }

    #[test]
    fn supports_svg_document_boundary_tokens() {
        let start = SvgToken::StartSvg;
        let end = SvgToken::EndSvg;

        assert_eq!(start, SvgToken::StartSvg);
        assert_eq!(end, SvgToken::EndSvg);
    }

    #[test]
    fn represents_numeric_attribute_values() {
        let token = SvgToken::Number(42.5);

        assert_eq!(token, SvgToken::Number(42.5));
    }

    #[test]
    fn represents_textual_attribute_values() {
        let token = SvgToken::Text("red".to_string());

        assert_eq!(token, SvgToken::Text("red".to_string()));
    }

    #[test]
    fn represents_path_data() {
        let token = SvgToken::PathData("M 10 10 L 20 20".to_string());

        assert_eq!(token, SvgToken::PathData("M 10 10 L 20 20".to_string()));
    }

    #[test]
    fn identifies_svg_attributes() {
        let attributes = [
            SvgAttribute::X,
            SvgAttribute::Y,
            SvgAttribute::Width,
            SvgAttribute::Height,
            SvgAttribute::Cx,
            SvgAttribute::Cy,
            SvgAttribute::R,
            SvgAttribute::Rx,
            SvgAttribute::Ry,
            SvgAttribute::X1,
            SvgAttribute::Y1,
            SvgAttribute::X2,
            SvgAttribute::Y2,
            SvgAttribute::Points,
            SvgAttribute::D,
            SvgAttribute::Fill,
            SvgAttribute::Stroke,
            SvgAttribute::StrokeWidth,
            SvgAttribute::Transform,
            SvgAttribute::ViewBox,
        ];

        assert_eq!(attributes.len(), 20);
    }
}
