# M4 — SVG Language and Tokenizer

**Project:** CPUForge
**Initial Model:** SVG-1
**Status:** In Progress
**Milestone Start:** 17 December 2026

---

## 1. Objective

Establish a structured, canonical SVG language representation that can be tokenized, reconstructed, validated and serialized safely.

This milestone defines the language that SVG-1 will eventually learn to generate.

The implementation will prioritise predictable output, modular architecture, independent testing and minimal dependencies.

## 2. Architectural Principles

The SVG language and tokenizer will remain separate from the model architecture.

The implementation will follow these principles:

- Use a structured internal representation of SVG documents.
- Generate canonical SVG text through deterministic serialization.
- Keep SVG language definitions independent of model token identifiers.
- Use explicit interfaces between SVG representation, tokenization and validation.
- Avoid unnecessary dependencies and general-purpose parsing complexity.
- Ensure every component can be tested independently.

## 3. Initial SVG Language Scope

The initial supported graphical elements are:

- Rectangles.
- Circles and ellipses.
- Lines.
- Polygons.
- Basic paths.
- Groups.

Initial supported attributes include:

- Position and dimensions.
- Geometric coordinates.
- Fill and stroke.
- Stroke width.
- Basic transformations.

The supported path commands and transformation syntax will be explicitly defined during implementation.

Unsupported SVG features must be rejected rather than silently accepted.

## 4. Canonical Representation

SVG documents will use a structured internal representation rather than relying on raw SVG text as their primary representation.

The representation should provide:

- A defined SVG document structure.
- Explicit graphical element types.
- Typed element attributes.
- Consistent attribute handling.
- Predictable element ordering.
- Deterministic serialization.

Canonical serialization will ensure equivalent supported documents produce consistent output.

The existing `SvgDocument` implementation will be reviewed and extended without unnecessarily breaking its existing public interface.

## 5. Tokenizer and Vocabulary

The tokenizer will convert supported SVG structures into a consistent sequence of tokens.

Deliverables include:

- Initial SVG vocabulary.
- Explicit token types.
- Token identifiers.
- Deterministic tokenization.
- Detokenization and reconstruction.
- Handling of numeric and textual attribute values.
- Validation of unknown or unsupported tokens.

SVG language tokens will remain separate from model-specific token embedding and processing structures.

## 6. Structural Validation and Safety

The SVG subsystem must validate documents before they are serialized for rendering.

Validation will cover:

- Document structure.
- Supported element types.
- Attribute validity.
- Required element properties.
- Numeric values and coordinate data.
- Balanced group and element structure.
- Unsupported or malformed input.

Scripts, event-handler attributes, embedded HTML and arbitrary external resource references must not be executed or loaded.

The implementation will use an explicit allowlist of supported language features.

## 7. Serialization and Rendering Integration

The subsystem will provide deterministic SVG serialization.

Requirements:

- Valid internal representations can be serialized.
- Serialized output follows the canonical format.
- Invalid structures are rejected.
- Generated documents can be inspected safely.
- Rendering integration must not execute scripts or load arbitrary external resources.

A full graphical rendering engine is not required for this milestone.

## 8. Testing and Verification

Testing will cover:

- SVG element representation.
- Attribute handling.
- Canonical serialization.
- Tokenizer correctness.
- Detokenizer reconstruction.
- Token sequence consistency.
- Structural validation.
- Invalid input rejection.
- Unsupported feature rejection.
- Safety boundaries.

Known input/output examples will be used to verify correctness.

All workspace tests, formatting checks and applicable static analysis must pass before milestone completion.

## 9. Deliverables

- Canonical SVG representation.
- Initial SVG vocabulary.
- Tokenizer.
- Detokenizer.
- Structural validation.
- SVG serialization.
- Safe rendering integration.
- Independent component tests.
- Updated technical documentation.

## 10. Completion Criteria

M4 will be considered complete when:

- Supported SVG documents can be represented structurally.
- Supported documents can be tokenized.
- Token sequences can be reconstructed.
- Canonical serialization produces predictable output.
- Valid documents pass structural validation.
- Invalid and unsupported documents are detected.
- Scripts and arbitrary external resources cannot be executed or loaded.
- All required tests and workspace verification checks pass.
- Implementation and verification results are documented.

---

## Development Principle

**Finesse over force. Simplicity over complexity.**

Build a small, well-defined SVG language first. Extend it only when there is a demonstrated need.