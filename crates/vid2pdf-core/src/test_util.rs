//! Helpers shared by this crate's unit tests.

use std::{fs, path::Path};

/// Assert that two floating point values differ by less than `tolerance`, with optional context
/// formatted as for [`format!`].
macro_rules! assert_close {
    ($actual:expr, $expected:expr, $tolerance:expr $(,)?) => {{
        let (actual, expected, tolerance) = ($actual, $expected, $tolerance);
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {expected} ± {tolerance}, got {actual}"
        );
    }};
    ($actual:expr, $expected:expr, $tolerance:expr, $($context:tt)+) => {{
        let (actual, expected, tolerance) = ($actual, $expected, $tolerance);
        assert!(
            (actual - expected).abs() < tolerance,
            "expected {expected} ± {tolerance}, got {actual}: {}",
            format_args!($($context)+)
        );
    }};
}
pub(crate) use assert_close;

/// Create an empty file at `path`, including its parent directories.
pub(crate) fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"").unwrap();
}
