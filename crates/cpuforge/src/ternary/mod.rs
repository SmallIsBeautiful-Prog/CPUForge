//! Ternary weights and computation

//! Ternary weight representations.
//!
//! This module defines the three permitted weight values:
//! - Negative one (-1)
//! - Zero (0)
//! - Positive one (+1)
//!
//! It does not implement computation kernels.

/// A ternary weight with exactly three possible values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum TernaryWeight {
    /// Represents -1.
    Negative = -1,

    /// Represents 0.
    Zero = 0,

    /// Represents +1.
    Positive = 1,
}

impl TernaryWeight {
    /// Returns the weight as an 8-bit signed integer.
    pub const fn value(self) -> i8 {
        self as i8
    }

    /// Converts an integer into a ternary weight.
    ///
    /// Returns `None` if the value is not -1, 0 or +1.
    pub const fn from_i8(value: i8) -> Option<Self> {
        match value {
            -1 => Some(Self::Negative),
            0 => Some(Self::Zero),
            1 => Some(Self::Positive),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ternary_weights_have_expected_values() {
        assert_eq!(TernaryWeight::Negative.value(), -1);
        assert_eq!(TernaryWeight::Zero.value(), 0);
        assert_eq!(TernaryWeight::Positive.value(), 1);
    }

    #[test]
    fn converts_valid_integer_values() {
        assert_eq!(TernaryWeight::from_i8(-1), Some(TernaryWeight::Negative));
        assert_eq!(TernaryWeight::from_i8(0), Some(TernaryWeight::Zero));
        assert_eq!(TernaryWeight::from_i8(1), Some(TernaryWeight::Positive));
    }

    #[test]
    fn rejects_invalid_integer_values() {
        assert_eq!(TernaryWeight::from_i8(-2), None);
        assert_eq!(TernaryWeight::from_i8(2), None);
        assert_eq!(TernaryWeight::from_i8(i8::MIN), None);
        assert_eq!(TernaryWeight::from_i8(i8::MAX), None);
    }

    #[test]
    fn ternary_weights_can_be_copied() {
        let original = TernaryWeight::Negative;
        let copied = original;

        assert_eq!(original, copied);
    }

    #[test]
    fn ternary_weights_can_be_used_as_hash_keys() {
        use std::collections::HashSet;

        let mut weights = HashSet::new();

        weights.insert(TernaryWeight::Negative);
        weights.insert(TernaryWeight::Zero);
        weights.insert(TernaryWeight::Positive);

        assert_eq!(weights.len(), 3);
    }
}
