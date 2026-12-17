use crate::numerical::{Accumulator, Activation};
use crate::ternary::TernaryWeight;

use super::{CpuBackend, CpuError};

/// Scalar CPU implementation of ternary-weighted computation.
///
/// Positive weights add activations, negative weights subtract them,
/// and zero weights contribute nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScalarCpuBackend;

impl CpuBackend for ScalarCpuBackend {
    fn ternary_weighted_sum(
        &self,
        activations: &[Activation],
        weights: &[TernaryWeight],
    ) -> Result<Accumulator, CpuError> {
        if activations.len() != weights.len() {
            return Err(CpuError::LengthMismatch);
        }

        let mut total = Accumulator::default();

        for (activation, weight) in activations.iter().zip(weights.iter()) {
            let value = i32::from(activation.value());

            total = match weight {
                TernaryWeight::Positive => total.checked_add(value),
                TernaryWeight::Negative => total.checked_sub(value),
                TernaryWeight::Zero => continue,
            }
            .map_err(|_| CpuError::AccumulatorOverflow)?;
        }

        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::CpuError;

    fn activation(value: i8) -> Activation {
        Activation::new(value)
    }

    #[test]
    fn positive_weights_add_activations() {
        let backend = ScalarCpuBackend;
        let activations = [activation(10), activation(20)];
        let weights = [TernaryWeight::Positive, TernaryWeight::Positive];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), 30);
    }

    #[test]
    fn negative_weights_subtract_activations() {
        let backend = ScalarCpuBackend;
        let activations = [activation(10), activation(20)];
        let weights = [TernaryWeight::Negative, TernaryWeight::Negative];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), -30);
    }

    #[test]
    fn zero_weights_are_skipped() {
        let backend = ScalarCpuBackend;
        let activations = [activation(10), activation(20), activation(30)];
        let weights = [
            TernaryWeight::Positive,
            TernaryWeight::Zero,
            TernaryWeight::Positive,
        ];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), 40);
    }

    #[test]
    fn mixed_weights_produce_correct_result() {
        let backend = ScalarCpuBackend;
        let activations = [
            activation(10),
            activation(20),
            activation(30),
            activation(40),
        ];
        let weights = [
            TernaryWeight::Positive,
            TernaryWeight::Negative,
            TernaryWeight::Zero,
            TernaryWeight::Positive,
        ];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), 30);
    }

    #[test]
    fn negative_activations_are_handled_correctly() {
        let backend = ScalarCpuBackend;
        let activations = [activation(-10), activation(-20)];
        let weights = [TernaryWeight::Positive, TernaryWeight::Negative];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), 10);
    }

    #[test]
    fn empty_inputs_return_zero() {
        let backend = ScalarCpuBackend;

        let result = backend.ternary_weighted_sum(&[], &[]).unwrap();

        assert_eq!(result.value(), 0);
    }

    #[test]
    fn mismatched_lengths_return_error() {
        let backend = ScalarCpuBackend;
        let activations = [activation(10)];
        let weights = [TernaryWeight::Positive, TernaryWeight::Negative];

        let result = backend.ternary_weighted_sum(&activations, &weights);

        assert!(matches!(result, Err(CpuError::LengthMismatch)));
    }

    #[test]
    fn activation_i8_boundaries_are_handled_correctly() {
        let backend = ScalarCpuBackend;

        let activations = [
            activation(i8::MIN),
            activation(i8::MAX),
            activation(i8::MIN),
            activation(i8::MAX),
        ];

        let weights = [
            TernaryWeight::Positive,
            TernaryWeight::Positive,
            TernaryWeight::Negative,
            TernaryWeight::Negative,
        ];

        let result = backend
            .ternary_weighted_sum(&activations, &weights)
            .unwrap();

        assert_eq!(result.value(), 0);
    }

    #[test]
    fn positive_and_negative_accumulator_overflow_return_error() {
        let backend = ScalarCpuBackend;

        let count = (i32::MAX as usize / i8::MAX as usize) + 1;

        let activations = vec![activation(i8::MAX); count];
        let mut weights = vec![TernaryWeight::Positive; count];

        let positive_result = backend.ternary_weighted_sum(&activations, &weights);

        assert!(matches!(
            positive_result,
            Err(CpuError::AccumulatorOverflow)
        ));

        weights.fill(TernaryWeight::Negative);

        let negative_result = backend.ternary_weighted_sum(&activations, &weights);

        assert!(matches!(
            negative_result,
            Err(CpuError::AccumulatorOverflow)
        ));
    }
}
