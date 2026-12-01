# M2 — Numerical Infrastructure

**Status:** Complete

## Objective

Establish the numerical representations, scaling rules, conversion operations and accumulation behaviour used throughout CPUForge.

The implementation prioritises CPU compatibility, memory efficiency, correctness and simplicity.

## Fixed Numerical Representations

| Component | Representation |
|---|---|
| Model weights | Ternary: -1, 0, +1 |
| Activations | Signed 8-bit integer (`i8`) |
| Accumulation | Signed 32-bit integer (`i32`) |
| Conversion scale | 32-bit floating point (`f32`) |

Existing numerical representations and the ternary weight type are reused.

## Numerical Rules

### Scaling

- Use a positive, finite `f32` scale.
- Begin with per-tensor scaling.
- A single scale applies to all values within the same tensor.
- Scale validation rejects zero, negative and non-finite values.

### Quantisation

Convert a real value into an 8-bit activation:

`q = round(x / scale)`

- Round to nearest integer.
- Halfway values round away from zero.
- Saturate results to the `i8` range.
- Reject non-finite input values.

### Dequantisation

Approximate the original real value:

`x ≈ q * scale`

Accumulator results use the activation scale when interpreting ternary weighted sums, provided the inputs share that scale.

### Accumulation

- Use `i32` arithmetic.
- Provide checked addition and subtraction.
- Detect overflow and return a numerical error.
- Never silently wrap accumulator values.

## Implementation

The existing `numerical` module provides:

- `Activation`: an `i8` activation representation.
- `Accumulator`: an `i32` accumulation representation.
- `Scale`: a validated positive, finite `f32` scaling factor.
- `NumericalError`: numerical operation errors.
- `Scale::quantize()`: converts finite `f32` values into saturated, rounded `i8` activations.
- `Scale::dequantize_activation()`: converts activations back to floating point.
- `Scale::dequantize_accumulator()`: interprets accumulator values using the supplied scale.
- `Accumulator::checked_add()` and `Accumulator::checked_sub()`: perform checked accumulation operations.

Scalar conversion operations require no heap allocation.

## Resource Constraints

- No dedicated GPU requirement.
- No unnecessary external dependencies.
- No heap allocation for scalar conversion operations.
- No duplicate full-sized FP32 model weights.
- Keep forward linear computation integer-based.
- Avoid unnecessary intermediate representations.

## Module Responsibilities

The existing `numerical` module owns:

- Activation and accumulator representations.
- Scale representation and validation.
- Quantisation and dequantisation.
- Checked accumulation.
- Numerical errors and validation tests.

The module remains independent of the model and CPU computation backend.

## Normalisation

No generic normalisation algorithm will be introduced without a defined mathematical requirement. Any normalisation needed by later model operations must be specified and tested before implementation.

## Testing and Verification

Tests cover:

- Valid and invalid scales.
- Positive and negative quantisation.
- Halfway rounding behaviour.
- Activation saturation boundaries.
- Non-finite input rejection.
- Dequantisation.
- Accumulator addition and subtraction.
- Positive and negative accumulator overflow.
- Numerical boundary conditions.

**Verification results:**

- `cargo fmt --all -- --check` — passed.
- `cargo check --workspace` — passed.
- `cargo test --workspace` — 55 passed, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.

## Completion Criteria

- Numerical operations have documented interfaces.
- Quantisation and dequantisation behave as specified.
- Accumulator overflow is detected.
- All numerical tests pass.
- The module remains independently testable.
- No unnecessary dependencies or memory allocations are introduced.

All M2 completion criteria have been met.

---

**CPUForge — Finesse over force. Simplicity over complexity.**