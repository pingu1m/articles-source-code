/// The core trampoline type.
///
/// `Done(value)` — computation finished.
/// `Call(thunk)`  — one more step to evaluate.
pub enum Bounce<T> {
    Done(T),
    Call(Box<dyn FnOnce() -> Bounce<T>>),
}

/// Drive a `Bounce` chain to completion in a simple loop —
/// no stack growth regardless of how many `Call` steps there are.
pub fn trampoline<T>(mut bounce: Bounce<T>) -> T {
    loop {
        match bounce {
            Bounce::Done(val) => return val,
            Bounce::Call(thunk) => bounce = thunk(),
        }
    }
}

/// Factorial implemented via the trampoline pattern.
/// Each step returns `Bounce::Call` instead of making a recursive call,
/// so the loop in `trampoline()` replaces stack frames with heap allocations.
pub fn factorial_trampoline(n: u64) -> u64 {
    fn step(n: u64, acc: u64) -> Bounce<u64> {
        if n <= 1 {
            Bounce::Done(acc)
        } else {
            Bounce::Call(Box::new(move || step(n - 1, n * acc)))
        }
    }
    trampoline(step(n, 1))
}

/// Demonstrate mutual recursion via trampolining.
/// `is_even` and `is_odd` call each other, but through `Bounce`
/// so they never deepen the call stack.
pub fn is_even_trampoline(n: u64) -> bool {
    fn is_even(n: u64) -> Bounce<bool> {
        if n == 0 {
            Bounce::Done(true)
        } else {
            Bounce::Call(Box::new(move || is_odd(n - 1)))
        }
    }

    fn is_odd(n: u64) -> Bounce<bool> {
        if n == 0 {
            Bounce::Done(false)
        } else {
            Bounce::Call(Box::new(move || is_even(n - 1)))
        }
    }

    trampoline(is_even(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factorial_trampoline_base_cases() {
        assert_eq!(factorial_trampoline(0), 1);
        assert_eq!(factorial_trampoline(1), 1);
    }

    #[test]
    fn test_factorial_trampoline_known_value() {
        assert_eq!(factorial_trampoline(10), 3_628_800);
        assert_eq!(factorial_trampoline(20), 2_432_902_008_176_640_000);
    }

    #[test]
    fn test_factorial_trampoline_matches_naive() {
        use crate::factorial::{factorial_recursive, factorial_tail};
        for n in 0..=20 {
            let expected = factorial_recursive(n);
            assert_eq!(factorial_trampoline(n), expected, "trampoline mismatch at {n}");
            assert_eq!(factorial_tail(n), expected, "tail mismatch at {n}");
        }
    }

    #[test]
    fn test_is_even_trampoline() {
        assert!(is_even_trampoline(0));
        assert!(!is_even_trampoline(1));
        assert!(is_even_trampoline(100));
        assert!(!is_even_trampoline(99));
    }

    #[test]
    fn test_mutual_recursion_deep() {
        // 100 000 mutual calls — would blow the stack without trampolining.
        assert!(is_even_trampoline(100_000));
        assert!(!is_even_trampoline(100_001));
    }
}
