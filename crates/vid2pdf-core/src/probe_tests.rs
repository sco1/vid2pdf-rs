use super::*;
use crate::test_util::assert_close;

#[test]
fn typical_output() {
    let info = parse_probe_output(
        "streams.stream.0.avg_frame_rate=\"30/1\"\n\
         streams.stream.0.duration=\"12.500000\"\n\
         format.duration=\"12.500000\"\n",
    );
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
    let info = parse_probe_output(
        "streams.stream.0.avg_frame_rate=\"10/1\"\r\nformat.duration=\"3.000000\"\r\n",
    );
    assert_eq!(info.duration, Some(3.0));
    assert_eq!(info.fps, Some(10.0));
}

#[test]
fn stream_length_wins_over_a_longer_container() {
    // E.g. audio that runs on after the last frame
    let info = parse_probe_output(
        "streams.stream.0.duration=\"20.000000\"\nformat.duration=\"21.000000\"\n",
    );
    assert_eq!(info.duration, Some(20.0));
}

#[test]
fn duration_tag_is_used_when_the_stream_has_no_length() {
    // As Matroska and WebM files report it
    let info = parse_probe_output(
        "streams.stream.0.duration=\"N/A\"\n\
         streams.stream.0.tags.DURATION=\"00:00:20.000000000\"\n\
         format.duration=\"21.023000\"\n",
    );
    assert_eq!(info.duration, Some(20.0));
}

#[test]
fn duration_tag_matches_any_case() {
    let info = parse_probe_output("streams.stream.0.tags.duration=\"00:01:05.500000000\"\n");
    assert_eq!(info.duration, Some(65.5));
}

#[test]
fn container_length_is_the_last_resort() {
    let info = parse_probe_output(
        "streams.stream.0.duration=\"N/A\"\n\
         streams.stream.0.tags.DURATION=\"unknown\"\n\
         format.duration=\"21.000000\"\n",
    );
    assert_eq!(info.duration, Some(21.0));
}

#[test]
fn fractional_frame_rate() {
    let info = parse_probe_output("streams.stream.0.avg_frame_rate=\"30000/1001\"\n");
    assert_close!(info.fps.unwrap(), 29.97, 0.001);
}

#[test]
fn unknown_values_become_none() {
    let info = parse_probe_output(
        "streams.stream.0.avg_frame_rate=\"0/0\"\n\
         streams.stream.0.duration=\"N/A\"\n\
         format.duration=\"N/A\"\n",
    );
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
    let info = parse_probe_output(
        "streams.stream.0.codec_name=\"h264\"\nformat.duration=\"4\"\nnot a key value line\n",
    );
    assert_eq!(info.duration, Some(4.0));
    assert_eq!(info.fps, None);
}

#[test]
fn malformed_rates_become_none() {
    for rate in ["30", "30/", "/1", "abc/1", "30/0", "-30/1"] {
        let info = parse_probe_output(&format!("streams.stream.0.avg_frame_rate=\"{rate}\"\n"));
        assert_eq!(info.fps, None, "{rate}");
    }
}

#[test]
fn missing_ffprobe_returns_none() {
    let dir = tempfile::tempdir().unwrap();
    let ffmpeg = dir.path().join("ffmpeg");
    assert_eq!(probe_video(&ffmpeg, Path::new("clip.mp4")), None);
}
