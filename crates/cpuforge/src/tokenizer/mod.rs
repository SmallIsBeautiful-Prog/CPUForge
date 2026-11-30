//! Tokenisation and reconstruction

//! Token representations and tokenization interfaces.
//!
//! This module defines the basic token identifier used to represent
//! sequences of model input and output tokens.
//!
//! Vocabulary design and tokenization algorithms are separate concerns.

/// Identifies an entry in a tokenizer vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TokenId(u32);

impl TokenId {
    /// Creates a token identifier.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the underlying identifier.
    pub const fn value(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_token_identifier() {
        let token = TokenId::new(42);

        assert_eq!(token.value(), 42);
    }

    #[test]
    fn supports_zero_identifier() {
        let token = TokenId::new(0);

        assert_eq!(token.value(), 0);
    }

    #[test]
    fn supports_maximum_identifier() {
        let token = TokenId::new(u32::MAX);

        assert_eq!(token.value(), u32::MAX);
    }

    #[test]
    fn token_identifiers_can_be_copied() {
        let original = TokenId::new(12);
        let copied = original;

        assert_eq!(original, copied);
    }

    #[test]
    fn token_identifiers_can_be_used_as_hash_keys() {
        use std::collections::HashSet;

        let mut tokens = HashSet::new();

        tokens.insert(TokenId::new(1));
        tokens.insert(TokenId::new(2));
        tokens.insert(TokenId::new(1));

        assert_eq!(tokens.len(), 2);
    }
}
