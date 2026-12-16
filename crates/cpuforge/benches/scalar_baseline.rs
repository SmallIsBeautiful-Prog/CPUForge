use std::hint::black_box;
use std::time::{Duration, Instant};

use cpuforge::cpu::{CpuBackend, ScalarCpuBackend};
use cpuforge::numerical::Activation;
use cpuforge::ternary::TernaryWeight;

fn make_data(size: usize) -> (Vec<Activation>, Vec<TernaryWeight>) {
    let activations = (0..size)
        .map(|i| {
            let value = ((i * 37 % 255) as i16 - 127) as i8;
            Activation::new(value)
        })
        .collect();

    let weights = (0..size)
        .map(|i| match i % 3 {
            0 => TernaryWeight::Positive,
            1 => TernaryWeight::Negative,
            _ => TernaryWeight::Zero,
        })
        .collect();

    (activations, weights)
}

fn measure(
    backend: &ScalarCpuBackend,
    activations: &[Activation],
    weights: &[TernaryWeight],
    iterations: usize,
) -> Duration {
    let start = Instant::now();

    for _ in 0..iterations {
        let result = backend
            .ternary_weighted_sum(black_box(activations), black_box(weights))
            .expect("benchmark computation should succeed");

        black_box(result);
    }

    start.elapsed()
}

fn main() {
    let backend = ScalarCpuBackend;

    let cases = [
        (64, 200_000),
        (256, 50_000),
        (1_024, 12_500),
        (4_096, 3_125),
    ];

    println!("CPUForge scalar backend baseline");
    println!("Five measurement rounds; median result");
    println!();
    println!(
        "{:>10} {:>14} {:>18} {:>18}",
        "Elements", "Iterations", "ns / operation", "ns / element"
    );

    for (size, iterations) in cases {
        let (activations, weights) = make_data(size);

        // Warm-up run.
        measure(&backend, &activations, &weights, 1_000);

        let mut samples = Vec::with_capacity(5);

        for _ in 0..5 {
            samples.push(measure(&backend, &activations, &weights, iterations));
        }

        samples.sort_by_key(Duration::as_nanos);

        let median_ns = samples[2].as_nanos() as f64 / iterations as f64;
        let ns_per_element = median_ns / size as f64;

        println!(
            "{:>10} {:>14} {:>18.2} {:>18.4}",
            size, iterations, median_ns, ns_per_element
        );
    }
}
