//! Shared numerical representations and operations.
//!
//! Responsible for numerical types, conversions,
//! scaling and numerical validation.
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

    /// Adds an i32 value, returning an error if the result overflows.
    pub fn checked_add(self, value: i32) -> Result<Self, NumericalError> {
        self.0
            .checked_add(value)
            .map(Self)
            .ok_or(NumericalError::AccumulatorOverflow)
    }

    /// Subtracts an i32 value, returning an error if the result overflows.
    pub fn checked_sub(self, value: i32) -> Result<Self, NumericalError> {
        self.0
            .checked_sub(value)
            .map(Self)
            .ok_or(NumericalError::AccumulatorOverflow)
    }
}

/// Errors produced by numerical operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericalError {
    /// The scale is zero, negative or non-finite.
    InvalidScale,

    /// A numerical input is not finite.
    NonFiniteInput,

    /// An accumulator operation exceeds the i32 range.
    AccumulatorOverflow,
}

/// A positive, finite floating-point scaling factor.
///
/// Scales are used at numerical conversion boundaries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale(f32);

impl Scale {
    /// Creates a scale if the value is positive and finite.
    pub fn new(value: f32) -> Result<Self, NumericalError> {
        if !value.is_finite() || value <= 0.0 {
            return Err(NumericalError::InvalidScale);
        }

        Ok(Self(value))
    }

    /// Returns the underlying scaling factor.
    pub const fn value(self) -> f32 {
        self.0
    }

    /// Converts a finite floating-point value into an i8 activation.
    ///
    /// Rounds to nearest, with halfway values away from zero.
    /// Values outside the i8 range are saturated.
    pub fn quantize(self, value: f32) -> Result<Activation, NumericalError> {
        if !value.is_finite() {
            return Err(NumericalError::NonFiniteInput);
        }

        let scaled = value / self.0;

        if scaled >= i8::MAX as f32 {
            return Ok(Activation::new(i8::MAX));
        }

        if scaled <= i8::MIN as f32 {
            return Ok(Activation::new(i8::MIN));
        }

        Ok(Activation::new(scaled.round() as i8))
    }

    /// Converts an i8 activation back into a floating-point value.
    pub fn dequantize_activation(self, activation: Activation) -> f32 {
        activation.value() as f32 * self.0
    }

    /// Converts an i32 accumulator back into a floating-point value.
    pub fn dequantize_accumulator(self, accumulator: Accumulator) -> f32 {
        accumulator.value() as f32 * self.0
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

    #[test]
    fn scale_accepts_positive_finite_values() {
        let scale = Scale::new(0.01).unwrap();

        assert_eq!(scale.value(), 0.01);
    }

    #[test]
    fn scale_accepts_small_positive_values() {
        let scale = Scale::new(f32::MIN_POSITIVE).unwrap();

        assert_eq!(scale.value(), f32::MIN_POSITIVE);
    }

    #[test]
    fn scale_rejects_zero() {
        assert_eq!(Scale::new(0.0), Err(NumericalError::InvalidScale));
    }

    #[test]
    fn scale_rejects_negative_values() {
        assert_eq!(Scale::new(-0.5), Err(NumericalError::InvalidScale));
    }

    #[test]
    fn scale_rejects_non_finite_values() {
        assert_eq!(Scale::new(f32::NAN), Err(NumericalError::InvalidScale));
        assert_eq!(Scale::new(f32::INFINITY), Err(NumericalError::InvalidScale));
        assert_eq!(
            Scale::new(f32::NEG_INFINITY),
            Err(NumericalError::InvalidScale)
        );
    }

    #[test]
    fn quantize_converts_positive_values() {
        let scale = Scale::new(0.5).unwrap();

        assert_eq!(scale.quantize(2.0).unwrap().value(), 4);
    }

    #[test]
    fn quantize_converts_negative_values() {
        let scale = Scale::new(0.5).unwrap();

        assert_eq!(scale.quantize(-2.0).unwrap().value(), -4);
    }

    #[test]
    fn quantize_rounds_halfway_values_away_from_zero() {
        let scale = Scale::new(1.0).unwrap();

        assert_eq!(scale.quantize(2.5).unwrap().value(), 3);
        assert_eq!(scale.quantize(-2.5).unwrap().value(), -3);
    }

    #[test]
    fn quantize_saturates_at_i8_boundaries() {
        let scale = Scale::new(1.0).unwrap();

        assert_eq!(scale.quantize(1000.0).unwrap().value(), i8::MAX);
        assert_eq!(scale.quantize(-1000.0).unwrap().value(), i8::MIN);
    }

    #[test]
    fn quantize_rejects_non_finite_input() {
        let scale = Scale::new(1.0).unwrap();

        assert_eq!(
            scale.quantize(f32::NAN),
            Err(NumericalError::NonFiniteInput)
        );
        assert_eq!(
            scale.quantize(f32::INFINITY),
            Err(NumericalError::NonFiniteInput)
        );
    }

    #[test]
    fn quantize_handles_division_overflow_by_saturating() {
        let scale = Scale::new(f32::MIN_POSITIVE).unwrap();

        assert_eq!(scale.quantize(f32::MAX).unwrap().value(), i8::MAX);
        assert_eq!(scale.quantize(-f32::MAX).unwrap().value(), i8::MIN);
    }

    #[test]
    fn dequantize_restores_approximate_activation_value() {
        let scale = Scale::new(0.5).unwrap();
        let activation = Activation::new(4);

        assert_eq!(scale.dequantize_activation(activation), 2.0);
    }

    #[test]
    fn dequantize_restores_accumulator_value() {
        let scale = Scale::new(0.5).unwrap();
        let accumulator = Accumulator::new(100);

        assert_eq!(scale.dequantize_accumulator(accumulator), 50.0);
    }

    #[test]
    fn accumulator_checked_add() {
        let accumulator = Accumulator::new(100);

        assert_eq!(accumulator.checked_add(50).unwrap().value(), 150);
    }

    #[test]
    fn accumulator_checked_sub() {
        let accumulator = Accumulator::new(100);

        assert_eq!(accumulator.checked_sub(50).unwrap().value(), 50);
    }

    #[test]
    fn accumulator_checked_add_supports_i32_boundaries() {
        let accumulator = Accumulator::new(i32::MAX - 1);

        assert_eq!(accumulator.checked_add(1).unwrap().value(), i32::MAX);
    }

    #[test]
    fn accumulator_checked_sub_supports_i32_boundaries() {
        let accumulator = Accumulator::new(i32::MIN + 1);

        assert_eq!(accumulator.checked_sub(1).unwrap().value(), i32::MIN);
    }

    #[test]
    fn accumulator_checked_add_detects_overflow() {
        let accumulator = Accumulator::new(i32::MAX);

        assert_eq!(
            accumulator.checked_add(1),
            Err(NumericalError::AccumulatorOverflow)
        );
    }

    #[test]
    fn accumulator_checked_sub_detects_underflow() {
        let accumulator = Accumulator::new(i32::MIN);

        assert_eq!(
            accumulator.checked_sub(1),
            Err(NumericalError::AccumulatorOverflow)
        );
    }
}
