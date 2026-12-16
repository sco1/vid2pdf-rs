use super::*;

#[test]
fn progress_frame_count() {
    assert_eq!(parse_progress_frame("frame=90"), Some(90));
    assert_eq!(parse_progress_frame("frame=0\r"), Some(0));
}

#[test]
fn other_progress_keys_are_ignored() {
    for line in [
        "fps=0.00",
        "out_time=00:00:03.000000",
        "progress=end",
        "drop_frames=0",
        "",
    ] {
        assert_eq!(parse_progress_frame(line), None, "{line}");
    }
}

#[test]
fn malformed_frame_count_is_ignored() {
    for line in ["frame=", "frame=N/A", "frame=-1", "frame=1.5"] {
        assert_eq!(parse_progress_frame(line), None, "{line}");
    }
}
