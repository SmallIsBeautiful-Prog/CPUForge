//! SVG tokenisation and reconstruction.
//!
//! This module defines generic token identifiers and the initial
//! SVG language vocabulary. SVG language tokens remain independent
//! of model-specific token identifiers.

use crate::svg::{SvgElement, SvgNode, SvgTree};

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

    /// Represents a two-dimensional SVG coordinate.
    Point(crate::svg::SvgPoint),

    /// Represents a textual attribute value.
    Text(String),

    /// Represents SVG path instructions.
    PathData(String),
}

/// An error encountered while converting an SVG tree into tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgTokenizeError {
    /// A numeric SVG value was not finite.
    NonFiniteNumber,
}

/// Converts a structured SVG document into an ordered token sequence.
///
/// Tokens are emitted in a deterministic order. Nested groups are
/// processed recursively, preserving their document structure.
pub fn tokenize_svg(tree: &SvgTree) -> Result<Vec<SvgToken>, SvgTokenizeError> {
    let mut tokens = Vec::new();

    tokens.push(SvgToken::StartSvg);

    if let Some(width) = tree.width {
        tokens.push(SvgToken::Attribute(SvgAttribute::Width));
        push_number(&mut tokens, width)?;
    }

    if let Some(height) = tree.height {
        tokens.push(SvgToken::Attribute(SvgAttribute::Height));
        push_number(&mut tokens, height)?;
    }

    if let Some(view_box) = tree.view_box {
        tokens.push(SvgToken::Attribute(SvgAttribute::ViewBox));
        push_number(&mut tokens, view_box.min_x)?;
        push_number(&mut tokens, view_box.min_y)?;
        push_number(&mut tokens, view_box.width)?;
        push_number(&mut tokens, view_box.height)?;
    }

    for node in &tree.children {
        tokenize_node(node, &mut tokens)?;
    }

    tokens.push(SvgToken::EndSvg);

    Ok(tokens)
}

fn tokenize_node(node: &SvgNode, tokens: &mut Vec<SvgToken>) -> Result<(), SvgTokenizeError> {
    let element_kind = match &node.element {
        SvgElement::Rect { .. } => SvgElementKind::Rect,
        SvgElement::Circle { .. } => SvgElementKind::Circle,
        SvgElement::Ellipse { .. } => SvgElementKind::Ellipse,
        SvgElement::Line { .. } => SvgElementKind::Line,
        SvgElement::Polygon { .. } => SvgElementKind::Polygon,
        SvgElement::Path { .. } => SvgElementKind::Path,
        SvgElement::Group { .. } => SvgElementKind::Group,
    };

    tokens.push(SvgToken::StartElement(element_kind));

    if let Some(fill) = &node.style.fill {
        tokens.push(SvgToken::Attribute(SvgAttribute::Fill));
        tokens.push(SvgToken::Text(fill.clone()));
    }

    if let Some(stroke) = &node.style.stroke {
        tokens.push(SvgToken::Attribute(SvgAttribute::Stroke));
        tokens.push(SvgToken::Text(stroke.clone()));
    }

    if let Some(stroke_width) = node.style.stroke_width {
        push_attribute_number(tokens, SvgAttribute::StrokeWidth, stroke_width)?;
    }

    if let Some(transform) = &node.transform {
        tokens.push(SvgToken::Attribute(SvgAttribute::Transform));
        tokens.push(SvgToken::Text(transform.clone()));
    }

    match &node.element {
        SvgElement::Rect {
            x,
            y,
            width,
            height,
        } => {
            push_attribute_number(tokens, SvgAttribute::X, *x)?;
            push_attribute_number(tokens, SvgAttribute::Y, *y)?;
            push_attribute_number(tokens, SvgAttribute::Width, *width)?;
            push_attribute_number(tokens, SvgAttribute::Height, *height)?;
        }
        SvgElement::Circle { cx, cy, r } => {
            push_attribute_number(tokens, SvgAttribute::Cx, *cx)?;
            push_attribute_number(tokens, SvgAttribute::Cy, *cy)?;
            push_attribute_number(tokens, SvgAttribute::R, *r)?;
        }
        SvgElement::Ellipse { cx, cy, rx, ry } => {
            push_attribute_number(tokens, SvgAttribute::Cx, *cx)?;
            push_attribute_number(tokens, SvgAttribute::Cy, *cy)?;
            push_attribute_number(tokens, SvgAttribute::Rx, *rx)?;
            push_attribute_number(tokens, SvgAttribute::Ry, *ry)?;
        }
        SvgElement::Line { x1, y1, x2, y2 } => {
            push_attribute_number(tokens, SvgAttribute::X1, *x1)?;
            push_attribute_number(tokens, SvgAttribute::Y1, *y1)?;
            push_attribute_number(tokens, SvgAttribute::X2, *x2)?;
            push_attribute_number(tokens, SvgAttribute::Y2, *y2)?;
        }
        SvgElement::Polygon { points } => {
            tokens.push(SvgToken::Attribute(SvgAttribute::Points));

            for point in points {
                if !point.x.is_finite() || !point.y.is_finite() {
                    return Err(SvgTokenizeError::NonFiniteNumber);
                }

                tokens.push(SvgToken::Point(*point));
            }
        }
        SvgElement::Path { data } => {
            tokens.push(SvgToken::Attribute(SvgAttribute::D));
            tokens.push(SvgToken::PathData(data.clone()));
        }
        SvgElement::Group { children } => {
            for child in children {
                tokenize_node(child, tokens)?;
            }
        }
    }

    tokens.push(SvgToken::EndElement);

    Ok(())
}

fn push_attribute_number(
    tokens: &mut Vec<SvgToken>,
    attribute: SvgAttribute,
    value: f64,
) -> Result<(), SvgTokenizeError> {
    tokens.push(SvgToken::Attribute(attribute));
    push_number(tokens, value)
}

fn push_number(tokens: &mut Vec<SvgToken>, value: f64) -> Result<(), SvgTokenizeError> {
    if !value.is_finite() {
        return Err(SvgTokenizeError::NonFiniteNumber);
    }

    tokens.push(SvgToken::Number(value));
    Ok(())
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

    #[test]
    fn represents_svg_coordinate_points() {
        let point = crate::svg::SvgPoint { x: 12.5, y: 24.75 };

        let token = SvgToken::Point(point);

        assert_eq!(token, SvgToken::Point(point));
    }

    #[test]
    fn tokenizes_empty_svg_tree() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: Vec::new(),
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(tokens, vec![SvgToken::StartSvg, SvgToken::EndSvg]);
    }

    #[test]
    fn tokenizes_svg_document_properties() {
        let tree = SvgTree {
            width: Some(800.0),
            height: Some(600.0),
            view_box: Some(crate::svg::SvgViewBox {
                min_x: 0.0,
                min_y: 0.0,
                width: 800.0,
                height: 600.0,
            }),
            children: Vec::new(),
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::Attribute(SvgAttribute::Width),
                SvgToken::Number(800.0),
                SvgToken::Attribute(SvgAttribute::Height),
                SvgToken::Number(600.0),
                SvgToken::Attribute(SvgAttribute::ViewBox),
                SvgToken::Number(0.0),
                SvgToken::Number(0.0),
                SvgToken::Number(800.0),
                SvgToken::Number(600.0),
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_rectangle() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Rect {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 50.0,
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Rect),
                SvgToken::Attribute(SvgAttribute::X),
                SvgToken::Number(10.0),
                SvgToken::Attribute(SvgAttribute::Y),
                SvgToken::Number(20.0),
                SvgToken::Attribute(SvgAttribute::Width),
                SvgToken::Number(100.0),
                SvgToken::Attribute(SvgAttribute::Height),
                SvgToken::Number(50.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_circle() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Circle {
                cx: 50.0,
                cy: 60.0,
                r: 25.0,
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Circle),
                SvgToken::Attribute(SvgAttribute::Cx),
                SvgToken::Number(50.0),
                SvgToken::Attribute(SvgAttribute::Cy),
                SvgToken::Number(60.0),
                SvgToken::Attribute(SvgAttribute::R),
                SvgToken::Number(25.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_ellipse() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Ellipse {
                cx: 75.0,
                cy: 40.0,
                rx: 50.0,
                ry: 25.0,
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Ellipse),
                SvgToken::Attribute(SvgAttribute::Cx),
                SvgToken::Number(75.0),
                SvgToken::Attribute(SvgAttribute::Cy),
                SvgToken::Number(40.0),
                SvgToken::Attribute(SvgAttribute::Rx),
                SvgToken::Number(50.0),
                SvgToken::Attribute(SvgAttribute::Ry),
                SvgToken::Number(25.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_line() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Line {
                x1: 10.0,
                y1: 20.0,
                x2: 150.0,
                y2: 80.0,
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Line),
                SvgToken::Attribute(SvgAttribute::X1),
                SvgToken::Number(10.0),
                SvgToken::Attribute(SvgAttribute::Y1),
                SvgToken::Number(20.0),
                SvgToken::Attribute(SvgAttribute::X2),
                SvgToken::Number(150.0),
                SvgToken::Attribute(SvgAttribute::Y2),
                SvgToken::Number(80.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_polygon() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Polygon {
                points: vec![
                    crate::svg::SvgPoint { x: 10.0, y: 20.0 },
                    crate::svg::SvgPoint { x: 100.0, y: 20.0 },
                    crate::svg::SvgPoint { x: 55.0, y: 90.0 },
                ],
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Polygon),
                SvgToken::Attribute(SvgAttribute::Points),
                SvgToken::Point(crate::svg::SvgPoint { x: 10.0, y: 20.0 }),
                SvgToken::Point(crate::svg::SvgPoint { x: 100.0, y: 20.0 }),
                SvgToken::Point(crate::svg::SvgPoint { x: 55.0, y: 90.0 }),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_path() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Path {
                data: "M 10 20 L 100 20 L 55 90 Z".to_string(),
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Path),
                SvgToken::Attribute(SvgAttribute::D),
                SvgToken::PathData("M 10 20 L 100 20 L 55 90 Z".to_string()),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_group() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Group {
                children: vec![SvgNode::new(SvgElement::Rect {
                    x: 10.0,
                    y: 20.0,
                    width: 100.0,
                    height: 50.0,
                })],
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Group),
                SvgToken::StartElement(SvgElementKind::Rect),
                SvgToken::Attribute(SvgAttribute::X),
                SvgToken::Number(10.0),
                SvgToken::Attribute(SvgAttribute::Y),
                SvgToken::Number(20.0),
                SvgToken::Attribute(SvgAttribute::Width),
                SvgToken::Number(100.0),
                SvgToken::Attribute(SvgAttribute::Height),
                SvgToken::Number(50.0),
                SvgToken::EndElement,
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_nested_svg_groups() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![SvgNode::new(SvgElement::Group {
                children: vec![SvgNode::new(SvgElement::Group {
                    children: vec![SvgNode::new(SvgElement::Circle {
                        cx: 50.0,
                        cy: 60.0,
                        r: 25.0,
                    })],
                })],
            })],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Group),
                SvgToken::StartElement(SvgElementKind::Group),
                SvgToken::StartElement(SvgElementKind::Circle),
                SvgToken::Attribute(SvgAttribute::Cx),
                SvgToken::Number(50.0),
                SvgToken::Attribute(SvgAttribute::Cy),
                SvgToken::Number(60.0),
                SvgToken::Attribute(SvgAttribute::R),
                SvgToken::Number(25.0),
                SvgToken::EndElement,
                SvgToken::EndElement,
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_element_styles() {
        let mut node = SvgNode::new(SvgElement::Circle {
            cx: 50.0,
            cy: 50.0,
            r: 25.0,
        });

        node.style.fill = Some("#ff00aa".to_string());
        node.style.stroke = Some("#00ffff".to_string());

        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![node],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Circle),
                SvgToken::Attribute(SvgAttribute::Fill),
                SvgToken::Text("#ff00aa".to_string()),
                SvgToken::Attribute(SvgAttribute::Stroke),
                SvgToken::Text("#00ffff".to_string()),
                SvgToken::Attribute(SvgAttribute::Cx),
                SvgToken::Number(50.0),
                SvgToken::Attribute(SvgAttribute::Cy),
                SvgToken::Number(50.0),
                SvgToken::Attribute(SvgAttribute::R),
                SvgToken::Number(25.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_stroke_width() {
        let mut node = SvgNode::new(SvgElement::Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        });

        node.style.stroke_width = Some(3.5);

        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![node],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Rect),
                SvgToken::Attribute(SvgAttribute::StrokeWidth),
                SvgToken::Number(3.5),
                SvgToken::Attribute(SvgAttribute::X),
                SvgToken::Number(10.0),
                SvgToken::Attribute(SvgAttribute::Y),
                SvgToken::Number(20.0),
                SvgToken::Attribute(SvgAttribute::Width),
                SvgToken::Number(100.0),
                SvgToken::Attribute(SvgAttribute::Height),
                SvgToken::Number(50.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn tokenizes_svg_transform() {
        let mut node = SvgNode::new(SvgElement::Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        });

        node.transform = Some("translate(10 20)".to_string());

        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![node],
        };

        let tokens = tokenize_svg(&tree).unwrap();

        assert_eq!(
            tokens,
            vec![
                SvgToken::StartSvg,
                SvgToken::StartElement(SvgElementKind::Rect),
                SvgToken::Attribute(SvgAttribute::Transform),
                SvgToken::Text("translate(10 20)".to_string()),
                SvgToken::Attribute(SvgAttribute::X),
                SvgToken::Number(10.0),
                SvgToken::Attribute(SvgAttribute::Y),
                SvgToken::Number(20.0),
                SvgToken::Attribute(SvgAttribute::Width),
                SvgToken::Number(100.0),
                SvgToken::Attribute(SvgAttribute::Height),
                SvgToken::Number(50.0),
                SvgToken::EndElement,
                SvgToken::EndSvg,
            ]
        );
    }

    #[test]
    fn rejects_non_finite_document_dimensions() {
        let tree = SvgTree {
            width: Some(f64::NAN),
            height: Some(100.0),
            view_box: None,
            children: vec![],
        };

        assert_eq!(tokenize_svg(&tree), Err(SvgTokenizeError::NonFiniteNumber));
    }

    #[test]
    fn rejects_non_finite_geometry_values() {
        let node = SvgNode::new(SvgElement::Circle {
            cx: f64::INFINITY,
            cy: 20.0,
            r: 10.0,
        });

        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![node],
        };

        assert_eq!(tokenize_svg(&tree), Err(SvgTokenizeError::NonFiniteNumber));
    }

    #[test]
    fn rejects_non_finite_polygon_coordinates() {
        let node = SvgNode::new(SvgElement::Polygon {
            points: vec![crate::svg::SvgPoint {
                x: 10.0,
                y: f64::NAN,
            }],
        });

        let tree = SvgTree {
            width: None,
            height: None,
            view_box: None,
            children: vec![node],
        };

        assert_eq!(tokenize_svg(&tree), Err(SvgTokenizeError::NonFiniteNumber));
    }

    #[test]
    fn rejects_non_finite_view_box_values() {
        let tree = SvgTree {
            width: None,
            height: None,
            view_box: Some(crate::svg::SvgViewBox {
                min_x: 0.0,
                min_y: 0.0,
                width: f64::INFINITY,
                height: 100.0,
            }),
            children: vec![],
        };

        assert_eq!(tokenize_svg(&tree), Err(SvgTokenizeError::NonFiniteNumber));
    }
}
