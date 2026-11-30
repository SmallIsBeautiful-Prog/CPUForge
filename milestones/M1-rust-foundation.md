# M1 — Rust Architecture and Foundation

**Project:** CPUForge  
**Milestone:** M1  
**Status:** Complete  
**Implementation Language:** Rust  
**Completion Date:** 2026-11-30

---

## 1. Objective

Establish the initial Rust development environment and software architecture for CPUForge.

The objective was to create a clean, modular and loosely coupled foundation supporting the development of SVG-1 and future CPU-native machine learning applications.

The focus was software structure, component boundaries, interfaces and testing.

No Transformer implementation, model training or production computation engine was required during this milestone.

## 2. Architectural Requirements

The implementation follows these principles:

- Modular architecture.
- Loose coupling between components.
- Clearly defined module responsibilities.
- Explicit public interfaces.
- Independently testable components.
- Minimal dependencies.
- Reusable computational functionality.
- No circular dependencies.
- Separation of application logic and computational functionality.

Modules expose defined interfaces rather than relying on another module's private implementation details.

## 3. Implemented Workspace Structure

The initial Cargo workspace contains one primary crate.

```text
CPUForge/
│
├── Cargo.toml
│
├── crates/
│   └── cpuforge/
│       ├── Cargo.toml
│       │
│       ├── src/
│       │   ├── lib.rs
│       │   ├── main.rs
│       │   │
│       │   ├── config/
│       │   ├── numerical/
│       │   ├── ternary/
│       │   ├── cpu/
│       │   ├── model/
│       │   ├── training/
│       │   ├── tokenizer/
│       │   └── svg/
│       │
│       └── tests/
│
├── milestones/
├── research/
├── scripts/
├── datasets/
├── models/
└── benchmarks/
```

The workspace uses Rust 2024 edition and Cargo workspace dependency management.

Additional crates may be introduced when independent development, testing or reuse justifies their separation.

## 4. Implemented Module Responsibilities

### config

Implemented:

- `RuntimeConfig`
- Default runtime configuration.
- Reproducibility seed.
- Configuration unit tests.

### numerical

Implemented:

- `Activation`, represented by `i8`.
- `Accumulator`, represented by `i32`.
- Explicit numerical wrapper types.
- Boundary and representation tests.

Quantisation algorithms, scaling and numerical conversion operations remain future work.

### ternary

Implemented:

- `TernaryWeight` enum.
- Exactly three permitted values: `-1`, `0` and `+1`.
- Safe integer-to-ternary conversion.
- Invalid-value rejection.
- Representation tests.

### cpu

Implemented:

- `CpuBackend` computation interface.
- `ternary_weighted_sum()` operation contract.
- `CpuError` error representation.
- Test implementation demonstrating ternary arithmetic.

The test implementation uses:

- Addition for positive weights.
- Subtraction for negative weights.
- Zero skipping for zero weights.

No multiplication is required for these ternary-weighted operations.

The test implementation is not a production CPU computation kernel. Backend optimisation and production execution remain future work.

### model

Implemented:

- `TernaryLinear` model primitive.
- Row-major ternary weight storage.
- Input and output dimension validation.
- Delegation to the CPU backend interface.
- Error propagation.
- Model unit tests.

This is an initial reusable model component, not a completed Transformer implementation.

### training

Established the module boundary and documentation.

No training algorithms, optimisers, gradient calculations or checkpoint functionality have been implemented.

Training implementation is deliberately deferred until its numerical and architectural requirements have been designed.

### tokenizer

Implemented:

- `TokenId` representation.
- Explicit token identifier construction and access.
- Token identifier tests.

Vocabulary design, encoding, decoding and tokenization algorithms remain future work.

### svg

Implemented:

- `SvgDocument` source representation.
- SVG source access.
- Byte-length reporting.
- Empty-document detection.
- Document representation tests.

SVG parsing, validation, sanitisation and rendering remain future work.

## 5. Interface and Dependency Design

The initial dependency direction is:

```text
config

numerical

ternary

cpu
 ├── numerical
 └── ternary

model
 ├── cpu
 ├── numerical
 └── ternary

training
 └── implementation deferred

tokenizer

svg
```

The tokenizer and SVG representation remain independent of model computation.

The model delegates ternary-weighted computation through the CPU backend interface rather than depending on a specific backend implementation.

This allows future CPU implementations and optimisations without requiring changes to the model's computational interface.

## 6. Application Initialisation

The executable uses the library's public configuration interface.

The application:

- Creates the default `RuntimeConfig`.
- Initialises successfully.
- Reports the configured random seed.
- Does not depend on unfinished model or training functionality.

Verified startup output:

```text
CPUForge initialised. Random seed: 0
```

## 7. Dependencies

No external Rust dependencies were introduced.

The initial implementation uses the Rust standard library.

This keeps the foundation lightweight and avoids unnecessary dependency coupling.

## 8. Testing and Verification

The implemented modules contain 36 unit tests.

The following commands were successfully executed:

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p cpuforge
```

All checks passed.

Verified:

- Workspace compilation.
- Library and executable compilation.
- Module-level unit tests.
- Ternary arithmetic behaviour.
- Model input and dimension validation.
- Application initialisation.
- Formatting.
- Clippy with warnings treated as errors.

## 9. Completion Criteria

| Requirement | Result |
|---|---|
| Cargo workspace builds | Complete |
| Primary crate builds | Complete |
| Initial module structure established | Complete |
| Module responsibilities documented | Complete |
| Public interfaces established | Complete |
| Basic configuration works | Complete |
| Unit testing infrastructure works | Complete |
| Application initialises successfully | Complete |
| Workspace tests pass | Complete |
| Formatting and Clippy checks pass | Complete |
| Architecture documented | Complete |

## 10. Deliverables

- Root Cargo workspace configuration.
- Primary CPUForge crate.
- Library and executable entry points.
- Eight logical modules.
- Initial public interfaces and foundational types.
- Ternary weighted-sum test implementation.
- Initial ternary linear model primitive.
- Configuration implementation.
- Unit testing infrastructure.
- Updated milestone documentation.

## 11. Deliberately Deferred

The following remain outside the completed M1 implementation:

- Production ternary computation kernels.
- Activation quantisation algorithms.
- Numerical scaling and conversion operations.
- Transformer implementation.
- Full tokenizer and vocabulary implementation.
- SVG parsing and validation.
- Training algorithms and optimisation.
- Dataset generation.
- Model inference.
- CPU performance optimisation.

These will be addressed in their respective milestones.

---

## 12. Milestone Result

**M1 — Rust Architecture and Foundation is complete.**

CPUForge now has a working Rust workspace, defined module boundaries, foundational numerical representations, a ternary computation interface, an initial model primitive, and a functioning application entry point.

The foundation remains dependency-free and modular.

**M1 Guiding Principle: Establish the architecture before implementing the intelligence.**

CPUForge will grow through independent, reusable components rather than becoming a tightly coupled application.

---