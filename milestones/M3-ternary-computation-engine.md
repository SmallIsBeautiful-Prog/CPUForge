
# M3 — Ternary Computation Engine

**Status:** In Progress

## Objective

Implement a reusable CPU computation engine for ternary-weighted linear operations.

The engine will provide a scalar reference implementation using integer arithmetic, with computation independent of the model architecture.

## Design Principles

- CPU-native execution without a GPU requirement.
- Ternary weights: {-1, 0, +1}.
- Signed 8-bit integer activations (`i8`).
- Signed 32-bit integer accumulation (`i32`).
- Checked arithmetic with explicit overflow reporting.
- Modular, loosely coupled and independently testable components.
- No unnecessary dependencies or premature optimisation.

## Computation Behaviour

For each activation and corresponding ternary weight:

- Positive (+1): add the activation to the accumulator.
- Negative (-1): subtract the activation from the accumulator.
- Zero (0): skip the contribution.

The operation must not require general multiplication for ternary weighting.

## Implementation Scope

### 1. Scalar CPU Backend

Implement a concrete scalar CPU backend using the existing `CpuBackend` interface.

The implementation must:

- Validate matching activation and weight lengths.
- Process inputs sequentially.
- Use checked accumulator operations.
- Return an explicit error on overflow.
- Return zero for empty inputs.
- Avoid unnecessary allocations and temporary buffers.

### 2. Error Handling

Extend CPU error handling to represent numerical accumulator overflow.

Errors must be propagated rather than silently ignored or converted into wrapped integer results.

### 3. Testing

Verify:

- Positive, negative and zero weights.
- Mixed ternary weights.
- Positive and negative activations.
- Minimum and maximum activation values.
- Empty inputs.
- Mismatched input lengths.
- Positive and negative accumulator overflow.
- Correct error propagation.

### 4. Computation Independence

The scalar computation implementation must remain independent of model-specific structures.

The backend should be reusable by other components through the established interface.

### 5. Initial Benchmarks

Establish an initial scalar computation baseline.

Record the benchmark method and measured results. Do not claim performance improvements without comparative measurements.

Packed storage, SIMD and other optimisations remain deferred until benchmark evidence justifies them.

## Completion Criteria

- Scalar CPU computation is implemented.
- All ternary weight values produce correct results.
- Accumulator overflow is detected and reported.
- Input validation behaves as specified.
- Tests pass across the workspace.
- Computation remains independent of model architecture.
- Initial benchmark results are documented.

## Verification

The following checks must pass:

- `cargo fmt --all -- --check`
- `cargo check --workspace`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`

## Milestone Outcome

A working, reusable scalar CPU computation engine providing the numerical foundation for subsequent model components.

### Implementation Progress — 15 December 2026

**Completed:**
- Implemented the scalar CPU backend in `cpu/scalar.rs`.
- Added ternary-weighted computation using positive, negative and zero weights.
- Added checked `i32` accumulation with explicit overflow handling.
- Added validation for mismatched input and weight lengths.
- Integrated `ScalarCpuBackend` with the model's `TernaryLinear` tests.
- Replaced the test-only backend with the real scalar implementation.

**Verification:**
- `cargo fmt --all -- --check` — passed.
- `cargo check --workspace` — passed.
- `cargo test --workspace` — 62 passed, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.

**Published implementation:**
- Commit: `eab75f8` — Implement scalar ternary CPU backend.
- Commit: `b17c9c6` — Integrate scalar backend with model layer.

### Initial Benchmark Results — 16 December 2026

**Benchmark:** `benches/scalar_baseline.rs`

**Methodology:**
- Optimised Rust benchmark build (`cargo bench`).
- Input sizes: 64, 256, 1,024 and 4,096 elements.
- Deterministic activation and ternary-weight data.
- Approximately equal proportions of positive, negative and zero weights.
- 1,000 warm-up iterations.
- Five measurement rounds per input size.
- Median execution time reported.
- No external benchmark dependencies.

**Results:**

| Elements | Run 1 (ns/op) | Run 2 (ns/op) |
|---:|---:|---:|
| 64 | 70.74 | 70.97 |
| 256 | 282.42 | 282.39 |
| 1,024 | 1,115.32 | 1,114.52 |
| 4,096 | 4,448.35 | 4,443.74 |

**Observations:**
- Execution time scales approximately linearly with input size.
- Measured cost remains close to 1.1 ns per element.
- Two independent benchmark runs produced closely consistent results.

These measurements establish an initial scalar baseline. They do not establish a performance improvement over another implementation or predict full model performance.

**Remaining M3 work:**
- Review benchmark coverage and results.
- Complete final verification.
- Evaluate future optimisation opportunities only when supported by benchmark evidence.

M3 remains In Progress.
