use super::*;

#[test]
fn typical_output() {
    let info = parse_probe_output("avg_frame_rate=30/1\nduration=12.500000\n");
    assert_eq!(
        info,
        VideoInfo {
            duration: Some(12.5),
            fps: Some(30.0)
        }
    );
}

#[test]
fn crlf_line_endings() {
    let info = parse_probe_output("avg_frame_rate=10/1\r\nduration=3.000000\r\n");
    assert_eq!(info.duration, Some(3.0));
    assert_eq!(info.fps, Some(10.0));
}

#[test]
fn fractional_frame_rate() {
    let info = parse_probe_output("avg_frame_rate=30000/1001\n");
    let fps = info.fps.unwrap();
    assert!((fps - 29.97).abs() < 0.001, "{fps}");
}

#[test]
fn unknown_values_become_none() {
    let info = parse_probe_output("avg_frame_rate=0/0\nduration=N/A\n");
    assert_eq!(
        info,
        VideoInfo {
            duration: None,
            fps: None
        }
    );
}

#[test]
fn missing_lines_become_none() {
    let info = parse_probe_output("");
    assert_eq!(info.duration, None);
    assert_eq!(info.fps, None);
}

#[test]
fn unknown_keys_are_ignored() {
    let info = parse_probe_output("codec_name=h264\nduration=4\n");
    assert_eq!(info.duration, Some(4.0));
    assert_eq!(info.fps, None);
}

#[test]
fn malformed_rates_become_none() {
    for rate in ["30", "30/", "/1", "abc/1", "30/0", "-30/1"] {
        let info = parse_probe_output(&format!("avg_frame_rate={rate}\n"));
        assert_eq!(info.fps, None, "{rate}");
    }
}

#[test]
fn missing_ffprobe_returns_none() {
    let dir = tempfile::tempdir().unwrap();
    let ffmpeg = dir.path().join("ffmpeg");
    assert_eq!(probe_video(&ffmpeg, Path::new("clip.mp4")), None);
}
