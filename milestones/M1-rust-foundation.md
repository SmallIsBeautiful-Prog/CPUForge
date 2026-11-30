# M1 — Rust Architecture and Foundation

**Project:** CPUForge  
**Milestone:** M1  
**Status:** Planned  
**Implementation Language:** Rust

---

## 1. Objective

Establish the initial Rust development environment and software architecture for CPUForge.

The objective is to create a clean, modular and loosely coupled foundation that supports the development of SVG-1 and future CPU-native machine learning applications.

No neural network computation or model training is required during this milestone.

The focus is software structure, component boundaries, interfaces and testing.

## 2. Architectural Requirements

The Rust implementation must follow these principles:

- Modular architecture.
- Loose coupling between components.
- Clearly defined module responsibilities.
- Explicit public interfaces.
- Independent component testing.
- Minimal dependencies.
- Reusable computational functionality.
- No circular dependencies.
- Separation of application logic and computational functionality.

Modules must not access another module's private implementation details.

## 3. Initial Workspace Structure

The initial implementation will use a Cargo workspace containing one primary crate.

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

This is an initial logical structure.

Additional crates may be introduced when independent development, testing or reuse justifies their separation.

## 4. Module Responsibilities

### config

Responsible for application and model configuration.

### numerical

Responsible for shared numerical representations, conversions and numerical operations.

### ternary

Responsible for ternary weight representation and ternary computation interfaces.

### cpu

Responsible for CPU execution infrastructure and computational kernel interfaces.

### model

Responsible for model architecture and model-related interfaces.

### training

Responsible for training infrastructure, optimisation and checkpoint interfaces.

### tokenizer

Responsible for tokenisation and reconstruction of model input and output sequences.

### svg

Responsible for SVG-specific generation, validation and rendering integration.

## 5. Interface Design

Each module must expose only the functionality required by other components.

Requirements:

- Public interfaces must be explicitly defined.
- Internal implementation details must remain private.
- Inputs and outputs must be documented.
- Error handling must be consistent.
- Interfaces should avoid unnecessary dependencies on other modules.

Function documentation must describe responsibilities, inputs, outputs and possible errors.

## 6. Dependency Management

Dependencies must be introduced deliberately.

Prefer Rust's standard library when it provides the required functionality.

External crates should be introduced only when they provide a clear benefit.

Avoid unnecessary frameworks and dependencies that increase complexity or resource requirements.

## 7. Testing Infrastructure

Establish:

- Module-level unit testing.
- Integration testing.
- Workspace-wide test execution.
- Compilation checks.
- Consistent error handling.

Each module must be independently testable where practical.

## 8. Application Initialisation

Establish a minimal application entry point.

The application must:

- Initialise successfully.
- Load basic configuration.
- Provide a clear execution entry point.
- Report initialisation errors.
- Avoid implementing unfinished model functionality.

## 9. Completion Criteria

M1 is complete when:

1. The Cargo workspace builds successfully.
2. The primary CPUForge crate builds successfully.
3. The initial module structure is established.
4. Module responsibilities are documented.
5. Public interfaces are defined.
6. Basic configuration handling works.
7. Unit and integration testing infrastructure works.
8. The application initialises successfully.
9. Workspace tests pass.
10. The architecture is documented and published.

## 10. Deliverables

- Root Cargo workspace configuration.
- Primary CPUForge crate.
- Initial module structure.
- Module interface documentation.
- Basic application initialisation.
- Configuration handling.
- Testing infrastructure.
- Updated project documentation.

## 11. Out of Scope

The following are deliberately excluded from M1:

- Ternary computation implementation.
- Activation quantisation implementation.
- Transformer implementation.
- Tokenizer implementation.
- Training algorithms.
- Dataset generation.
- Model inference.
- Performance optimisation.

These will be addressed in their respective milestones.

---

**M1 Guiding Principle: Establish the architecture before implementing the intelligence.**

CPUForge should grow through independent, reusable components rather than becoming a tightly coupled application.
