pub mod factorial;
pub mod stack_overflow;
pub mod tree_depth;
pub mod trampoline;

use std::time::Instant;

// ── Fibonacci variants for benchmarking ──────────────────────────────

/// Naive recursive Fibonacci — exponential time, stack-bound.
#[inline(never)]
fn fib_recursive(n: u32) -> u64 {
    if n <= 1 {
        n as u64
    } else {
        fib_recursive(n - 1) + fib_recursive(n - 2)
    }
}

/// Iterative Fibonacci using an explicit "stack" (really just two accumulators).
fn fib_iterative(n: u32) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 2..=n {
        let tmp = a + b;
        a = b;
        b = tmp;
    }
    b
}

/// Trampolined Fibonacci — linear time via CPS (continuation-passing style).
fn fib_trampoline(n: u32) -> u64 {
    use trampoline::{Bounce, trampoline as run};

    fn step(n: u32, a: u64, b: u64) -> Bounce<u64> {
        if n == 0 {
            Bounce::Done(a)
        } else {
            Bounce::Call(Box::new(move || step(n - 1, b, a + b)))
        }
    }
    run(step(n, 0, 1))
}

// ── Benchmark harness ────────────────────────────────────────────────

fn bench<F: Fn(u32) -> u64>(label: &str, f: F, inputs: &[u32]) {
    for &n in inputs {
        let start = Instant::now();
        let result = f(n);
        let elapsed = start.elapsed();
        println!("  {label:>12}  n={n:<4}  result={result:<22}  time={elapsed:?}");
    }
}

fn main() {
    let inputs = [20, 30, 40];

    println!("=== Fibonacci Benchmark ===\n");

    println!("[recursive]");
    bench("recursive", fib_recursive, &inputs);

    println!("\n[iterative]");
    bench("iterative", fib_iterative, &inputs);

    println!("\n[trampoline]");
    bench("trampoline", fib_trampoline, &inputs);

    // Sanity check: all three agree on small input.
    for &n in &[0, 1, 10, 20, 30] {
        let r = fib_recursive(n);
        let i = fib_iterative(n);
        let t = fib_trampoline(n);
        assert_eq!(r, i, "recursive vs iterative mismatch at n={n}");
        assert_eq!(r, t, "recursive vs trampoline mismatch at n={n}");
    }

    println!("\nAll sanity checks passed.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fib_variants_agree() {
        for n in 0..=30 {
            let r = fib_recursive(n);
            let i = fib_iterative(n);
            let t = fib_trampoline(n);
            assert_eq!(r, i, "recursive vs iterative at n={n}");
            assert_eq!(r, t, "recursive vs trampoline at n={n}");
        }
    }

    #[test]
    fn test_fib_known_values() {
        assert_eq!(fib_iterative(0), 0);
        assert_eq!(fib_iterative(1), 1);
        assert_eq!(fib_iterative(10), 55);
        assert_eq!(fib_iterative(20), 6765);
        assert_eq!(fib_iterative(30), 832040);
    }
}
