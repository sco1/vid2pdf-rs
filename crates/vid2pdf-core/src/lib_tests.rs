use super::*;

fn assert_send<T: Send>() {}
fn assert_send_sync<T: Send + Sync>() {}

/// Types that move between a caller's UI and worker threads must stay thread-safe.
///
/// This fails to compile, rather than at run time, if one of them stops being `Send` (or `Sync`).
#[test]
fn public_types_are_thread_safe() {
    assert_send::<ExtractOptions>();
    assert_send::<Extraction>();
    assert_send::<Frames>();
    assert_send::<Outcome>();
    assert_send::<RequestSize>();
    assert_send::<VideoInfo>();
    assert_send_sync::<Error>();
}
