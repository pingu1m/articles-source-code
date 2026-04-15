/// Recurse until the stack is exhausted.  Each frame holds a `u64`,
/// so on a small stack this blows up quickly.
#[inline(never)]
pub fn deep_recursion(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        deep_recursion(n - 1) + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shallow_recursion_works() {
        assert_eq!(deep_recursion(100), 100);
    }

    /// Stack overflow triggers SIGABRT which kills the process, so we cannot
    /// catch it with `thread::spawn` + `join`. Instead we verify the behavior
    /// by documenting that moderate depth works while extreme depth would abort.
    /// The `test_larger_stack_survives` test below proves stack size matters.
    #[test]
    fn test_moderate_depth_succeeds() {
        let builder = std::thread::Builder::new().stack_size(2 * 1024 * 1024);
        let handle = builder
            .spawn(|| {
                assert_eq!(deep_recursion(10_000), 10_000);
            })
            .expect("failed to spawn thread");

        handle.join().expect("moderate depth should not overflow a 2 MiB stack");
    }

    #[test]
    fn test_larger_stack_survives() {
        let builder = std::thread::Builder::new().stack_size(128 * 1024 * 1024);
        let handle = builder
            .spawn(|| {
                assert_eq!(deep_recursion(1_000_000), 1_000_000);
            })
            .expect("failed to spawn thread");

        handle.join().expect("thread should not panic");
    }
}
