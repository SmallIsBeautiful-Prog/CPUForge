//! CPU execution infrastructure

//! CPU computation interfaces.
//!
//! This module defines the contract for CPU-based computation.
//! Concrete computation kernels and optimisations are implemented
//! separately.

use crate::numerical::{Accumulator, Activation};
use crate::ternary::TernaryWeight;
mod scalar;

pub use scalar::ScalarCpuBackend;

/// Errors returned by CPU computation operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuError {
    /// The activation and weight collections have different lengths.
    LengthMismatch,

    /// The accumulator exceeded the supported i32 range.
    AccumulatorOverflow,
}

/// Defines the interface for CPU-based ternary computation.
pub trait CpuBackend {
    /// Computes the ternary weighted sum of activations and ternary weights.
    ///
    /// The result is accumulated using a 32-bit signed integer.
    fn ternary_weighted_sum(
        &self,
        activations: &[Activation],
        weights: &[TernaryWeight],
    ) -> Result<Accumulator, CpuError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestBackend;

    impl CpuBackend for TestBackend {
        fn ternary_weighted_sum(
            &self,
            activations: &[Activation],
            weights: &[TernaryWeight],
        ) -> Result<Accumulator, CpuError> {
            if activations.len() != weights.len() {
                return Err(CpuError::LengthMismatch);
            }

            let mut total: i32 = 0;

            for (activation, weight) in activations.iter().zip(weights.iter()) {
                let value = i32::from(activation.value());

                match weight {
                    TernaryWeight::Negative => total -= value,
                    TernaryWeight::Zero => {}
                    TernaryWeight::Positive => total += value,
                }
            }

            Ok(Accumulator::new(total))
        }
    }

    #[test]
    fn backend_computes_ternary_dot_product() {
        let backend = TestBackend;

        let activations = [
            Activation::new(10),
            Activation::new(20),
            Activation::new(30),
        ];

        let weights = [
            TernaryWeight::Positive,
            TernaryWeight::Negative,
            TernaryWeight::Zero,
        ];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert_eq!(result, Ok(Accumulator::new(-10)));
    }

    #[test]
    fn backend_handles_all_positive_weights() {
        let backend = TestBackend;

        let activations = [Activation::new(10), Activation::new(20)];

        let weights = [TernaryWeight::Positive, TernaryWeight::Positive];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert_eq!(result, Ok(Accumulator::new(30)));
    }

    #[test]
    fn backend_handles_all_negative_weights() {
        let backend = TestBackend;

        let activations = [Activation::new(10), Activation::new(20)];

        let weights = [TernaryWeight::Negative, TernaryWeight::Negative];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert_eq!(result, Ok(Accumulator::new(-30)));
    }

    #[test]
    fn backend_handles_zero_weights() {
        let backend = TestBackend;

        let activations = [Activation::new(10), Activation::new(20)];

        let weights = [TernaryWeight::Zero, TernaryWeight::Zero];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert_eq!(result, Ok(Accumulator::new(0)));
    }

    #[test]
    fn backend_rejects_mismatched_lengths() {
        let backend = TestBackend;

        let activations = [Activation::new(10), Activation::new(20)];

        let weights = [TernaryWeight::Positive];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert_eq!(result, Err(CpuError::LengthMismatch));
    }

    #[test]
    fn backend_handles_empty_inputs() {
        let backend = TestBackend;

        let result = backend.ternary_weighted_sum(&[], &[]);

        assert_eq!(result, Ok(Accumulator::new(0)));
    }
}
