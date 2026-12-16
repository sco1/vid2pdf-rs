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

#[test]
fn frame_number_from_file_name() {
    assert_eq!(frame_number(Path::new("dir/frame_00012.jpg")), Some(12));
    assert_eq!(frame_number(Path::new("frame_100000.png")), Some(100_000));
}

#[test]
fn frame_number_rejects_other_names() {
    for name in [
        "other.jpg",
        "frame_.jpg",
        "frame_abc.jpg",
        "frames_00001.jpg",
    ] {
        assert_eq!(frame_number(Path::new(name)), None, "{name}");
    }
}

#[test]
fn frames_sort_numerically_past_five_digits() {
    let mut paths: Vec<PathBuf> = ["frame_100000.jpg", "frame_99999.jpg", "frame_00001.jpg"]
        .map(PathBuf::from)
        .into();
    sort_frames(&mut paths);

    let expected: Vec<PathBuf> = ["frame_00001.jpg", "frame_99999.jpg", "frame_100000.jpg"]
        .map(PathBuf::from)
        .into();
    assert_eq!(paths, expected);
}
