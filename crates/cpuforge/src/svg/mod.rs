//! SVG generation and validation.
//!
//! This module defines the structured SVG representation.
//! Parsing, validation and serialization are implemented separately.

/// An SVG document represented as UTF-8 text.
///
/// Retained as a source-text container while the structured
/// SVG representation is developed.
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

/// A structured SVG document.
#[derive(Debug, Clone, PartialEq)]
pub struct SvgTree {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub view_box: Option<SvgViewBox>,
    pub children: Vec<SvgNode>,
}

impl SvgTree {
    /// Creates an empty SVG document tree.
    pub fn new() -> Self {
        Self {
            width: None,
            height: None,
            view_box: None,
            children: Vec::new(),
        }
    }
}

impl Default for SvgTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Defines the visible coordinate area of an SVG document.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgViewBox {
    pub min_x: f64,
    pub min_y: f64,
    pub width: f64,
    pub height: f64,
}

/// A point in SVG coordinate space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgPoint {
    pub x: f64,
    pub y: f64,
}

/// A node in the SVG document tree.
#[derive(Debug, Clone, PartialEq)]
pub struct SvgNode {
    pub element: SvgElement,
    pub style: SvgStyle,
    pub transform: Option<String>,
}

impl SvgNode {
    /// Creates a node with default styling and no transformation.
    pub fn new(element: SvgElement) -> Self {
        Self {
            element,
            style: SvgStyle::default(),
            transform: None,
        }
    }
}

/// Supported SVG graphical elements.
#[derive(Debug, Clone, PartialEq)]
pub enum SvgElement {
    Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
    },
    Ellipse {
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    Polygon {
        points: Vec<SvgPoint>,
    },
    Path {
        data: String,
    },
    Group {
        children: Vec<SvgNode>,
    },
}

/// Fill and stroke properties shared by SVG elements.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SvgStyle {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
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

    #[test]
    fn creates_empty_svg_tree() {
        let tree = SvgTree::new();

        assert!(tree.width.is_none());
        assert!(tree.height.is_none());
        assert!(tree.view_box.is_none());
        assert!(tree.children.is_empty());
    }

    #[test]
    fn creates_node_with_default_style() {
        let node = SvgNode::new(SvgElement::Circle {
            cx: 50.0,
            cy: 50.0,
            r: 20.0,
        });

        assert!(node.style.fill.is_none());
        assert!(node.style.stroke.is_none());
        assert!(node.transform.is_none());
    }

    #[test]
    fn supports_nested_groups() {
        let circle = SvgNode::new(SvgElement::Circle {
            cx: 50.0,
            cy: 50.0,
            r: 20.0,
        });

        let group = SvgNode::new(SvgElement::Group {
            children: vec![circle],
        });

        assert!(matches!(
            group.element,
            SvgElement::Group { children } if children.len() == 1
        ));
    }

    #[test]
    fn supports_fractional_coordinates() {
        let point = SvgPoint { x: 12.5, y: 24.75 };

        assert_eq!(point.x, 12.5);
        assert_eq!(point.y, 24.75);
    }
}
