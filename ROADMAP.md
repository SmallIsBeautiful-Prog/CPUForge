# CPUForge — Development Roadmap

**Project:** CPUForge  
**Initial Model:** SVG-1  
**Implementation:** Rust  
**Development Approach:** Open and incremental

---

## Project Direction

CPUForge will be developed incrementally, with each milestone producing a working and verifiable outcome.

The initial objective is to build a small, CPU-native language model capable of generating valid SVG graphics.

The development process prioritises:

- Modular and loosely coupled architecture.
- Ternary model weights.
- Eight-bit activations.
- Thirty-two-bit integer accumulation.
- CPU-only execution.
- Resource-efficient training and inference.
- Reusable computational components.
- Public documentation and reproducible results.

## Milestone Overview

| Milestone | Objective | Status |
|---|---|---|
| M0 | Project Foundation | Complete |
| M1 | Rust Architecture and Foundation | Complete |
| M2 | Numerical Infrastructure | Complete |
| M3 | Ternary Computation Engine | Complete |
| M4 | SVG Language and Tokenizer | In Progress |
| M5 | Transformer Model and Inference | Planned |
| M6 | Training Infrastructure | Planned |
| M7 | SVG Dataset and Training | Planned |
| M8 | Working SVG Generation | Planned |
| M9 | Optimisation and Initial Release | Planned |

---

## M0 — Project Foundation

**Objective:** Establish CPUForge as a publicly documented open-source project.

Deliverables:

- Public GitHub repository.
- Project README.
- Technical specification.
- Development roadmap.
- Project licensing decision.
- Initial development history.

Completion criteria:

- Core project documentation is published.
- Foundational technical decisions are documented.
- Public development structure is established.

## M1 — Rust Architecture and Foundation

**Objective:** Establish the software architecture and development environment.

Deliverables:

- Rust project workspace.
- Defined module responsibilities.
- Documented interfaces and dependencies.
- Initial application entry point.
- Configuration handling.
- Testing infrastructure.

Architectural requirements:

- Modular and loosely coupled components.
- Independent component testing.
- Reusable computational interfaces.
- No unnecessary crate separation.
- No circular dependencies.

Completion criteria:

- Project builds successfully.
- Core modules have defined responsibilities.
- Module interfaces can be tested independently.
- A basic application can initialise the project.

## M2 — Numerical Infrastructure

**Objective:** Establish the numerical representations used throughout SVG-1.

Deliverables:

- Ternary weight representation.
- Eight-bit activation representation.
- Thirty-two-bit accumulation.
- Scaling and conversion operations.
- Rounding, clipping and saturation rules.
- Numerical validation tests.

Completion criteria:

- Numerical representations behave as specified.
- Conversion and accumulation tests pass.
- Overflow and boundary behaviour are defined.
- Numerical operations have documented interfaces.

## M3 — Ternary Computation Engine

**Objective:** Implement efficient CPU-native linear computation using ternary weights.

Deliverables:

- Ternary weight storage.
- Ternary linear operations.
- Addition and subtraction computation paths.
- Zero-contribution skipping.
- Integer accumulation.
- Initial CPU computation benchmarks.

Completion criteria:

- Ternary linear operations produce correct results.
- All supported weight values are tested.
- Numerical edge cases are validated.
- Computation is independent of the model architecture.
- Reusable interfaces are available to other components.

## M4 — SVG Language and Tokenizer

**Objective:** Establish the language the model will learn and generate.

Deliverables:

- Canonical SVG representation.
- Initial vocabulary.
- Tokenizer.
- Detokenizer.
- Structural validation.
- SVG serialization.
- Safe rendering integration.

Initial supported elements:

- Rectangles.
- Circles and ellipses.
- Lines.
- Polygons.
- Basic paths.
- Groups.
- Fill and stroke attributes.
- Basic transformations.

Completion criteria:

- Supported SVG documents can be tokenized.
- Token sequences can be reconstructed.
- Valid documents pass structural validation.
- Invalid documents are detected.
- Rendering does not execute scripts or load arbitrary external resources.

## M5 — Transformer Model and Inference

**Objective:** Implement the initial decoder-only Transformer.

Deliverables:

- Token embeddings.
- Positional information.
- Attention mechanism.
- Feed-forward layers.
- Transformer blocks.
- Output projection.
- Autoregressive generation.
- Model configuration and loading.

Numerical requirements:

- Ternary forward-pass weights.
- Eight-bit forward-pass activations.
- Thirty-two-bit integer accumulation where specified.
- Explicit numerical scaling and conversion.

Completion criteria:

- Model initialisation works.
- Forward computation passes component tests.
- Autoregressive inference produces token sequences.
- Model inference operates without a GPU.

## M6 — Training Infrastructure

**Objective:** Implement the training system required to train SVG-1 from scratch.

Deliverables:

- Loss calculation.
- Gradient computation.
- Training update mechanism.
- Ternary weight quantisation during training.
- Eight-bit forward-pass activation handling.
- Optimiser implementation.
- Training configuration.
- Checkpoint saving and restoration.

Training design requirements:

- Avoid a separate full-sized FP32 reference model.
- Keep training state resource-efficient.
- Preserve ternary forward-pass weights.
- Separate training functionality from inference functionality.
- Support reproducible training configurations.

Completion criteria:

- Training can execute on CPU.
- Weight updates produce valid ternary forward weights.
- Training state can be saved and restored.
- A small controlled training task completes successfully.

## M7 — SVG Dataset and Training

**Objective:** Establish the initial training dataset and train SVG-1.

Deliverables:

- Synthetic SVG dataset generator.
- Structured graphical examples.
- Training and validation datasets.
- Dataset validation tools.
- Training scripts.
- Training progress records.

Initial graphical subjects may include:

- Geometric shapes.
- Simple objects.
- Houses and buildings.
- Trees and plants.
- Landscapes.
- Simple illustrations.

Dataset requirements:

- Valid SVG structure.
- Consistent tokenisation.
- Controlled graphical variation.
- Reproducible generation.
- Separation of training and validation examples.

Completion criteria:

- Dataset generation is reproducible.
- Dataset examples pass SVG validation.
- Training executes from randomly initialised model parameters.
- Training progress and model checkpoints are recorded.

## M8 — Working SVG Generation

**Objective:** Produce a complete working SVG generation system.

Deliverables:

- Trained SVG-1 model.
- Generation interface.
- Configurable generation parameters.
- SVG reconstruction.
- Structural validation.
- Rendering and output inspection.

Completion criteria:

- The model generates SVG token sequences.
- Generated sequences can be reconstructed into SVG documents.
- Invalid output is detected and handled.
- Valid output can be rendered.
- Generation can be performed using CPU-only execution.

This milestone establishes the first complete CPUForge application.

## M9 — Optimisation and Initial Release

**Objective:** Prepare SVG-1 for public use and establish measurable performance.

Deliverables:

- Performance benchmarks.
- Memory measurements.
- Inference measurements.
- Training performance measurements.
- Documentation and usage instructions.
- Reproducible example configurations.
- Initial public release.

Evaluation criteria:

- Model size.
- Memory consumption.
- Training time.
- Inference speed.
- Token generation throughput.
- SVG validity.
- Output quality.
- Hardware portability.

Optimisations must be supported by measurements and must preserve correctness.

Completion criteria:

- A reproducible working release is available.
- Installation and usage instructions are documented.
- Benchmark methodology and results are published.
- Known limitations are documented.
- Source code and project documentation are publicly available.

---

## Public Development Process

Every milestone will have a corresponding public development record.

Development updates should include:

- Objective.
- Work completed.
- Files and components introduced.
- Tests performed.
- Results obtained.
- Problems encountered.
- Decisions made.
- Remaining work.

Significant milestones may receive GitHub Releases.

Working code, scripts and reproducible results should be published as they become available.

## Future Development

SVG-1 is the first application, not the ultimate limit of CPUForge.

Once the underlying computational infrastructure is established, future projects may investigate:

- Other language model applications.
- Image generation.
- Audio generation.
- Reusable CPU-native model architectures.
- Additional efficient computational methods.

Future applications should reuse existing components wherever practical.

## Guiding Principle

**Build something useful. Measure what it achieves. Share how it works.**

CPUForge will prioritise working software, accessible computing and transparent development over unnecessary experimentation.

---

**CPUForge — Rethinking how AI computes.**
