//! Neural network architecture

//! Model components and reusable model primitives.
//!
//! This module contains model-level structures. Computation is delegated
//! to the CPU backend interface rather than implemented here.

use crate::cpu::{CpuBackend, CpuError};
use crate::numerical::{Accumulator, Activation};
use crate::ternary::TernaryWeight;

/// Errors returned by model operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// Model dimensions must both be greater than zero.
    InvalidDimensions,

    /// The requested model dimensions overflow the supported size.
    DimensionOverflow,

    /// The number of weights does not match the model dimensions.
    InvalidWeightCount { expected: usize, actual: usize },

    /// The input length does not match the model's expected input size.
    InputSizeMismatch { expected: usize, actual: usize },

    /// A CPU backend operation failed.
    Cpu(CpuError),
}

/// A linear layer with ternary weights.
///
/// Weights are stored in row-major order:
/// each output contains one consecutive row of input weights.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TernaryLinear {
    input_size: usize,
    output_size: usize,
    weights: Vec<TernaryWeight>,
}

impl TernaryLinear {
    /// Creates a linear layer from dimensions and row-major weights.
    pub fn new(
        input_size: usize,
        output_size: usize,
        weights: Vec<TernaryWeight>,
    ) -> Result<Self, ModelError> {
        if input_size == 0 || output_size == 0 {
            return Err(ModelError::InvalidDimensions);
        }

        let expected = input_size
            .checked_mul(output_size)
            .ok_or(ModelError::DimensionOverflow)?;

        if weights.len() != expected {
            return Err(ModelError::InvalidWeightCount {
                expected,
                actual: weights.len(),
            });
        }

        Ok(Self {
            input_size,
            output_size,
            weights,
        })
    }

    /// Returns the expected number of input activations.
    pub const fn input_size(&self) -> usize {
        self.input_size
    }

    /// Returns the number of output values.
    pub const fn output_size(&self) -> usize {
        self.output_size
    }

    /// Computes the layer output using the supplied CPU backend.
    pub fn forward(
        &self,
        input: &[Activation],
        backend: &dyn CpuBackend,
    ) -> Result<Vec<Accumulator>, ModelError> {
        if input.len() != self.input_size {
            return Err(ModelError::InputSizeMismatch {
                expected: self.input_size,
                actual: input.len(),
            });
        }

        let mut output = Vec::with_capacity(self.output_size);

        for weights in self.weights.chunks_exact(self.input_size) {
            let value = backend
                .ternary_weighted_sum(input, weights)
                .map_err(ModelError::Cpu)?;

            output.push(value);
        }

        Ok(output)
    }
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

            let mut total = 0_i32;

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
    fn creates_valid_linear_layer() {
        let layer = TernaryLinear::new(
            2,
            2,
            vec![
                TernaryWeight::Positive,
                TernaryWeight::Negative,
                TernaryWeight::Zero,
                TernaryWeight::Positive,
            ],
        );

        assert!(layer.is_ok());

        let layer = layer.unwrap();

        assert_eq!(layer.input_size(), 2);
        assert_eq!(layer.output_size(), 2);
    }

    #[test]
    fn rejects_zero_dimensions() {
        let result = TernaryLinear::new(0, 2, Vec::new());

        assert_eq!(result, Err(ModelError::InvalidDimensions));
    }

    #[test]
    fn rejects_incorrect_weight_count() {
        let result = TernaryLinear::new(2, 2, vec![TernaryWeight::Positive]);

        assert_eq!(
            result,
            Err(ModelError::InvalidWeightCount {
                expected: 4,
                actual: 1,
            })
        );
    }

    #[test]
    fn rejects_dimension_overflow() {
        let result = TernaryLinear::new(usize::MAX, 2, Vec::new());

        assert_eq!(result, Err(ModelError::DimensionOverflow));
    }

    #[test]
    fn computes_linear_layer_output() {
        let layer = TernaryLinear::new(
            3,
            2,
            vec![
                TernaryWeight::Positive,
                TernaryWeight::Negative,
                TernaryWeight::Zero,
                TernaryWeight::Positive,
                TernaryWeight::Positive,
                TernaryWeight::Negative,
            ],
        )
        .unwrap();

        let input = [
            Activation::new(10),
            Activation::new(20),
            Activation::new(30),
        ];

        let output = layer.forward(&input, &TestBackend).unwrap();

        assert_eq!(output, vec![Accumulator::new(-10), Accumulator::new(0)]);
    }

    #[test]
    fn rejects_incorrect_input_size() {
        let layer =
            TernaryLinear::new(2, 1, vec![TernaryWeight::Positive, TernaryWeight::Negative])
                .unwrap();

        let input = [Activation::new(10)];

        let result = layer.forward(&input, &TestBackend);

        assert_eq!(
            result,
            Err(ModelError::InputSizeMismatch {
                expected: 2,
                actual: 1,
            })
        );
    }
}
