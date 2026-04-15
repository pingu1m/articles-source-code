/// Classic recursive factorial — each call adds a new stack frame.
#[inline(never)]
pub fn factorial_recursive(n: u64) -> u64 {
    if n <= 1 {
        1
    } else {
        n * factorial_recursive(n - 1)
    }
}

/// Tail-recursive factorial — the recursive call is in tail position,
/// but Rust/LLVM does **not** guarantee it will be optimized into a loop.
#[inline(never)]
pub fn factorial_tail(n: u64) -> u64 {
    fn helper(n: u64, acc: u64) -> u64 {
        if n <= 1 {
            acc
        } else {
            helper(n - 1, n * acc)
        }
    }
    helper(n, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factorial_recursive_base_cases() {
        assert_eq!(factorial_recursive(0), 1);
        assert_eq!(factorial_recursive(1), 1);
    }

    #[test]
    fn test_factorial_recursive_known_value() {
        assert_eq!(factorial_recursive(10), 3_628_800);
    }

    #[test]
    fn test_factorial_tail_base_cases() {
        assert_eq!(factorial_tail(0), 1);
        assert_eq!(factorial_tail(1), 1);
    }

    #[test]
    fn test_factorial_tail_known_value() {
        assert_eq!(factorial_tail(10), 3_628_800);
    }

    #[test]
    fn test_both_variants_agree() {
        for n in 0..=20 {
            assert_eq!(
                factorial_recursive(n),
                factorial_tail(n),
                "mismatch at n = {n}"
            );
        }
    }
}
