//! Application and model configuration

//! Shared application and runtime configuration.
//!
//! This module defines configuration values used across CPUForge.
//! It does not load configuration from files or environment variables.

/// Default random seed used by CPUForge.
///
/// A fixed default makes initial experiments reproducible.
pub const DEFAULT_SEED: u64 = 0;

/// Runtime configuration shared by CPUForge components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// Seed used by operations requiring random numbers.
    pub seed: u64,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self { seed: DEFAULT_SEED }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_configuration_uses_default_seed() {
        let config = RuntimeConfig::default();

        assert_eq!(config.seed, DEFAULT_SEED);
    }

    #[test]
    fn configuration_accepts_custom_seed() {
        let config = RuntimeConfig { seed: 12345 };

        assert_eq!(config.seed, 12345);
    }

    #[test]
    fn configuration_can_be_copied() {
        let original = RuntimeConfig { seed: 42 };
        let copied = original;

        assert_eq!(original, copied);
    }
}
