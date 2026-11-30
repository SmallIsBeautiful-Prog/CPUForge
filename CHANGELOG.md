# CPUForge — Changelog

All notable changes to CPUForge will be documented in this file.

This changelog records project development, architectural decisions, new functionality, improvements and important corrections.

The format follows a simplified Keep a Changelog structure.

---

## [Unreleased]

### Planned

- Develop production ternary computation kernels.
- Implement numerical scaling and conversion operations.
- Establish activation quantisation infrastructure.
- Design the SVG vocabulary and tokenization algorithms.
- Develop the Transformer architecture.
- Design training infrastructure.

---

## [0.1.0] — 2026-11-30

### Added

- Created the public CPUForge GitHub repository.
- Published the initial project README.
- Published the technical specification.
- Published the development roadmap.
- Established the initial SVG-1 development direction.
- Defined ternary weights and 8-bit activations as fixed numerical requirements.
- Established modular and loosely coupled architecture as a foundational engineering requirement.
- Adopted public development and milestone documentation.

### Established

- Rust as the implementation language.
- CPU-only execution as the initial target.
- SVG generation as the first application.
- Open development as a permanent project principle.

### M1 — Rust Architecture and Foundation

- Established the Cargo workspace and primary `cpuforge` crate.
- Created library and executable entry points.
- Established eight logical modules: `config`, `numerical`, `ternary`, `cpu`, `model`, `training`, `tokenizer` and `svg`.
- Implemented `RuntimeConfig` with a reproducibility seed.
- Implemented `Activation` using `i8`.
- Implemented `Accumulator` using `i32`.
- Implemented `TernaryWeight` with exactly three permitted values: `-1`, `0` and `+1`.
- Established the `CpuBackend` interface and `ternary_weighted_sum()` operation.
- Added a test implementation demonstrating addition, subtraction and zero skipping for ternary weights.
- Implemented the initial `TernaryLinear` model primitive.
- Established the `TokenId` representation.
- Implemented the initial `SvgDocument` representation.
- Established the training module boundary; training functionality remains deferred.
- Added 36 unit tests across the implemented modules.
- Verified workspace compilation, tests, formatting and Clippy.
- Verified application initialisation through the library's public configuration interface.
- Introduced no external Rust dependencies.

**M1 Status: Complete.**

---

**CPUForge — Rethinking how AI computes.**