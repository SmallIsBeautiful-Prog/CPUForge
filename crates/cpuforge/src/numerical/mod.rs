//! Shared numerical representations and operations.
//!
//! Responsible for numerical types, conversions,
//! scaling and numerical validation.

//! Foundational numerical representations.
//!
//! This module defines the numeric types used throughout CPUForge.
//! It establishes explicit representations without implementing
//! quantisation, scaling or computational operations.

/// An 8-bit signed activation value.
///
/// The underlying representation is `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Activation(i8);

impl Activation {
    /// Creates an activation from an 8-bit signed integer.
    pub const fn new(value: i8) -> Self {
        Self(value)
    }

    /// Returns the underlying integer value.
    pub const fn value(self) -> i8 {
        self.0
    }
}

/// A 32-bit signed accumulation value.
///
/// The underlying representation is `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Accumulator(i32);

impl Accumulator {
    /// Creates an accumulator from a 32-bit signed integer.
    pub const fn new(value: i32) -> Self {
        Self(value)
    }

    /// Returns the underlying integer value.
    pub const fn value(self) -> i32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activation_preserves_i8_value() {
        let activation = Activation::new(-100);

        assert_eq!(activation.value(), -100);
    }

    #[test]
    fn activation_supports_i8_boundaries() {
        assert_eq!(Activation::new(i8::MIN).value(), i8::MIN);
        assert_eq!(Activation::new(i8::MAX).value(), i8::MAX);
    }

    #[test]
    fn accumulator_preserves_i32_value() {
        let accumulator = Accumulator::new(100_000);

        assert_eq!(accumulator.value(), 100_000);
    }

    #[test]
    fn accumulator_supports_i32_boundaries() {
        assert_eq!(Accumulator::new(i32::MIN).value(), i32::MIN);
        assert_eq!(Accumulator::new(i32::MAX).value(), i32::MAX);
    }

    #[test]
    fn numerical_types_default_to_zero() {
        assert_eq!(Activation::default().value(), 0);
        assert_eq!(Accumulator::default().value(), 0);
    }

    #[test]
    fn numerical_types_can_be_copied() {
        let activation = Activation::new(12);
        let copied_activation = activation;

        let accumulator = Accumulator::new(500);
        let copied_accumulator = accumulator;

        assert_eq!(activation, copied_activation);
        assert_eq!(accumulator, copied_accumulator);
    }
}
