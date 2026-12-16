use super::*;

fn probed(duration: Option<f64>, fps: Option<f64>) -> Option<VideoInfo> {
    Some(VideoInfo { duration, fps })
}

fn confirm(span_seconds: f64, fps: Option<f64>) -> SizeCheck {
    SizeCheck::Confirm(LargeRequest { span_seconds, fps })
}

#[test]
fn short_clip_with_fps_proceeds() {
    let check = assess(None, None, probed(Some(30.0), Some(30.0)));
    assert_eq!(check, SizeCheck::Proceed);
}

#[test]
fn long_clip_with_fps_needs_confirmation() {
    let check = assess(None, None, probed(Some(180.0), Some(30.0)));
    assert_eq!(check, confirm(180.0, Some(30.0)));
}

#[test]
fn frame_threshold_is_exclusive() {
    // 120 s at 30 fps is exactly 3600 frames
    let at_limit = assess(None, Some("2:00"), probed(Some(600.0), Some(30.0)));
    assert_eq!(at_limit, SizeCheck::Proceed);

    let over_limit = assess(None, Some("2:01"), probed(Some(600.0), Some(30.0)));
    assert_eq!(over_limit, confirm(121.0, Some(30.0)));
}

#[test]
fn high_frame_rate_lowers_the_span_limit() {
    // 90 s at 60 fps is 5400 frames, over the limit despite being under 120 s
    let check = assess(None, Some("1:30"), probed(Some(600.0), Some(60.0)));
    assert_eq!(check, confirm(90.0, Some(60.0)));
}

#[test]
fn start_and_end_define_the_span() {
    let check = assess(Some("1:00"), Some("4:00"), probed(Some(600.0), Some(30.0)));
    assert_eq!(check, confirm(180.0, Some(30.0)));
}

#[test]
fn start_without_end_runs_to_duration() {
    let check = assess(Some("9:00"), None, probed(Some(600.0), Some(30.0)));
    assert_eq!(check, SizeCheck::Proceed);
}

#[test]
fn end_past_duration_is_capped() {
    let check = assess(None, Some("99:00"), probed(Some(60.0), Some(30.0)));
    assert_eq!(check, SizeCheck::Proceed);
}

#[test]
fn without_fps_span_threshold_applies() {
    let short = assess(None, Some("2:00"), None);
    assert_eq!(short, SizeCheck::Proceed);

    let long = assess(None, Some("2:01"), None);
    assert_eq!(long, confirm(121.0, None));
}

#[test]
fn probed_duration_without_fps_uses_span_threshold() {
    let check = assess(None, None, probed(Some(300.0), None));
    assert_eq!(check, confirm(300.0, None));
}

#[test]
fn no_end_and_no_probe_proceeds() {
    assert_eq!(assess(Some("1:00"), None, None), SizeCheck::Proceed);
    assert_eq!(assess(None, None, None), SizeCheck::Proceed);
}

#[test]
fn unparseable_timestamp_proceeds() {
    let info = probed(Some(3600.0), Some(30.0));
    assert_eq!(assess(Some("500ms"), None, info), SizeCheck::Proceed);
    assert_eq!(assess(None, Some("5m"), info), SizeCheck::Proceed);
}

#[test]
fn end_before_start_proceeds() {
    let check = assess(Some("5:00"), Some("1:00"), probed(Some(600.0), Some(30.0)));
    assert_eq!(check, SizeCheck::Proceed);
}

#[test]
fn estimated_frames_rounds() {
    let request = LargeRequest {
        span_seconds: 180.0,
        fps: Some(30000.0 / 1001.0),
    };
    assert_eq!(request.estimated_frames(), Some(5395));
}

#[test]
fn display_with_fps() {
    let request = LargeRequest {
        span_seconds: 180.0,
        fps: Some(30.0),
    };
    assert_eq!(request.to_string(), "~5400 frames (3:00 at 30 fps)");
}

#[test]
fn display_with_fractional_fps() {
    let request = LargeRequest {
        span_seconds: 180.0,
        fps: Some(30000.0 / 1001.0),
    };
    assert_eq!(request.to_string(), "~5395 frames (3:00 at 29.97 fps)");
}

#[test]
fn display_without_fps() {
    let request = LargeRequest {
        span_seconds: 3725.0,
        fps: None,
    };
    assert_eq!(request.to_string(), "a 1:02:05 span");
}
