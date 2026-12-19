use std::sync::atomic::{AtomicBool, Ordering};

/// Whether an optional cancel flag has been set; `None` is never cancelled.
///
/// The flag carries no other data and is only polled between steps of work, so relaxed ordering
/// is enough.
pub(crate) fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
}

#[cfg(test)]
#[path = "cancel_tests.rs"]
mod tests;
