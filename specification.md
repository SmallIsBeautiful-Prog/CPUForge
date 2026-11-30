# CPUForge — Technical Specification

**Project:** CPUForge  
**Initial Model:** SVG-1  
**Implementation Language:** Rust  
**Development Approach:** Open development

---

## 1. Project Objective

CPUForge aims to develop practical, CPU-native machine learning systems through efficient computational methods and modular software architecture.

The initial objective is to build a small language model from scratch that generates Scalable Vector Graphics (SVG).

The project will investigate how neural network computation can be implemented efficiently on ordinary CPU hardware, reducing dependence on specialised accelerators.

The underlying computational components should be reusable across future models and applications.

## 2. Foundational Principles

### 2.1 CPU-First Computing

CPUForge is designed for CPU execution.

A dedicated GPU must not be a requirement for building, training or running the initial model.

### 2.2 Ternary Weights

The initial model will use three possible weight values:

- −1
- 0
- +1

The ternary representation is a fixed architectural requirement.

Linear operations should exploit these values to replace general multiplication with addition, subtraction and skipped zero contributions.

### 2.3 Eight-Bit Activations

Model activations will use an 8-bit integer representation.

This is a fixed numerical design decision.

Four-bit activation experimentation is outside the scope of this project.

### 2.4 Integer Accumulation

Linear computation will use 32-bit integer accumulation to provide sufficient range for intermediate sums.

Scaling, normalisation and conversion between numerical representations must be explicitly defined.

### 2.5 Modular and Loosely Coupled Architecture

CPUForge must be designed as a collection of independent, reusable components.

Requirements:

- Every module has a clearly defined responsibility.
- Components communicate through explicit interfaces.
- Dependencies are minimised and intentional.
- Modules can be tested independently.
- Implementations can be replaced without unnecessarily affecting other components.
- Shared computational functionality must not be duplicated across applications.
- Application-specific functionality must remain separate from the underlying computation engine.

The architecture must support future models without requiring the core system to be redesigned.

### 2.6 Simplicity

Prefer straightforward implementations over unnecessary abstraction.

Avoid introducing dependencies, frameworks or architectural complexity without a demonstrated benefit.

## 3. Numerical Architecture

The initial numerical configuration is fixed:

| Component | Representation |
|---|---|
| Model weights | Ternary: −1, 0, +1 |
| Activations | 8-bit integers |
| Accumulation | 32-bit integers |
| Forward linear computation | Integer arithmetic |

Training may require additional numerical representations for gradients, optimiser state and intermediate calculations.

These training representations must not change the requirement that model weights used in the forward computation are ternary.

The training implementation should minimise memory consumption and unnecessary precision.

Quantisation, scaling, rounding, clipping and saturation behaviour must be documented and tested.

## 4. Initial Model Architecture

SVG-1 will initially use a small decoder-only Transformer.

The model will be trained from scratch.

Its purpose is to learn structured SVG generation rather than general-purpose language understanding.

The architecture will include:

- Token embeddings.
- Positional information.
- Transformer blocks.
- Attention mechanisms.
- Feed-forward layers.
- Output projection.
- Autoregressive token generation.

Exact dimensions, layer counts, attention configuration and vocabulary size will be established during architecture design.

The model must remain small enough to operate within resource-constrained environments.

## 5. Training Architecture

The training system must support:

- Training from scratch.
- Ternary forward-pass weights.
- Eight-bit forward-pass activations.
- Gradient calculation.
- Weight updates and ternary quantisation.
- Configurable training parameters.
- Model checkpointing and restoration.
- Dataset loading and validation.

Training must be designed around resource efficiency.

The system should avoid maintaining a separate, full-sized floating-point reference model.

Any higher-precision training state must be justified by its role in optimisation and kept as resource-efficient as practical.

Training and inference should be separate architectural components.

## 6. SVG Language and Generation

SVG-1 will generate valid SVG documents.

The initial language will use a restricted, well-defined subset of SVG.

Initial graphical elements will include:

- Rectangles.
- Circles and ellipses.
- Lines.
- Polygons.
- Basic paths.
- Groups.
- Fill and stroke attributes.
- Basic transformations.

The tokenizer will use a canonical representation to reduce unnecessary variation in training sequences.

The SVG subsystem must provide:

- Tokenisation.
- Detokenisation.
- Structural validation.
- SVG generation.
- Safe rendering and inspection.

Generated documents must be validated before rendering.

Scripts and arbitrary external resources must not be executed or loaded.

## 7. CPU Computation Engine

The computational engine will provide reusable CPU-native operations.

Initial responsibilities include:

- Ternary weight storage.
- Ternary linear operations.
- Eight-bit activation handling.
- Integer accumulation.
- Numerical scaling and conversion.
- Memory management.
- CPU execution and optimisation.

The engine should separate mathematical operations from their underlying CPU implementations.

This allows future optimisation without changing the model architecture or application interfaces.

SIMD and parallel execution may be introduced where they provide measurable benefits and remain portable.

## 8. Modular Software Architecture

CPUForge will use Rust modules and, where justified, independent crates.

The architecture will separate the following responsibilities:

| Component | Responsibility |
|---|---|
| Model | Transformer architecture and model configuration |
| Ternary computation | Ternary representation and linear operations |
| CPU engine | CPU execution and computational kernels |
| Training | Gradients, optimisation and checkpoints |
| Tokenizer | SVG language tokenisation |
| SVG subsystem | Generation, validation and rendering integration |
| Application | Configuration and user-facing operation |

These are logical responsibilities, not a requirement to create a separate crate for each component immediately.

Crate boundaries will be introduced when they provide genuine independence, reuse or testing benefits.

Circular dependencies must be avoided.

## 9. Testing and Validation

Every major component must have independently testable behaviour.

Testing will cover:

- Ternary weight representation.
- Integer arithmetic correctness.
- Activation quantisation.
- Accumulation behaviour.
- Numerical scaling and conversion.
- Tokenizer correctness.
- SVG structural validity.
- Training and checkpoint restoration.
- Model inference.
- End-to-end SVG generation.

Known input/output examples should be used to verify computational correctness.

## 10. Benchmarking

CPUForge will measure actual performance rather than assume improvements.

Relevant measurements include:

- Memory consumption.
- Model size.
- Training time.
- Inference time.
- Token generation speed.
- CPU utilisation.
- SVG generation validity.
- Output quality.

Benchmarks must document their environment, configuration and methodology without exposing private developer hardware information.

Performance claims must be supported by reproducible results.

## 11. Open Development

CPUForge will be developed publicly through GitHub.

The development process will include:

- Public technical specifications.
- Architectural decisions.
- Source code and scripts.
- Milestone documentation.
- Testing results.
- Benchmarks.
- Research findings.
- Documented limitations and failed approaches.

Proposed features must be distinguished from implemented and verified functionality.

Documentation should evolve alongside the source code.

## 12. Scope and Non-Goals

The initial scope is deliberately focused.

SVG-1 will prioritise a working, useful CPU-native model.

The following are outside the initial scope:

- General-purpose language modelling.
- GPU-dependent execution.
- Four-bit activation experimentation.
- Maintaining a parallel full-sized FP32 reference model.
- Supporting every SVG feature.
- Premature optimisation without benchmarks.
- Unnecessary framework dependencies.

Future CPUForge applications may explore other generation domains, including image and audio, using reusable computational components.

## 13. Architectural Decision Policy

Major architectural decisions must be documented before implementation.

Changes should include:

- The original requirement.
- The proposed change.
- The reason for the change.
- Expected benefits.
- Potential costs or trade-offs.
- Testing required to validate the decision.

Fixed architectural requirements should not be changed casually.

## 14. Guiding Principle

**Finesse over force. Simplicity over complexity.**

CPUForge exists to investigate how useful machine learning can be made more accessible through efficient computation, thoughtful architecture and open development.

We aim to build working systems, measure their performance and share the results with the community.

---

**CPUForge — Rethinking how AI computes.**