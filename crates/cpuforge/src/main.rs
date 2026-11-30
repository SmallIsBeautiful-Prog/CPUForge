//! CPUForge application entry point.

use cpuforge::config::RuntimeConfig;

fn main() {
    let config = RuntimeConfig::default();

    println!("CPUForge initialised. Random seed: {}", config.seed);
}
