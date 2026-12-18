use super::*;

/// NTSC video's frame rate, about 29.97 fps.
const NTSC_FPS: f64 = 30000.0 / 1001.0;

fn probed(duration: Option<f64>, fps: Option<f64>) -> Option<VideoInfo> {
    Some(VideoInfo { duration, fps })
}

/// Size a request for the given start and end times.
fn request_size(start: Option<&str>, end: Option<&str>, info: Option<VideoInfo>) -> RequestSize {
    let opts = ExtractOptions {
        start: start.map(Into::into),
        end: end.map(Into::into),
        ..Default::default()
    };
    RequestSize::new(&opts, info)
}

fn size(span_seconds: Option<f64>, fps: Option<f64>) -> RequestSize {
    RequestSize { span_seconds, fps }
}

#[test]
fn short_clip_with_fps_proceeds() {
    let request = request_size(None, None, probed(Some(30.0), Some(30.0)));
    assert_eq!(request, size(Some(30.0), Some(30.0)));
    assert!(!request.needs_confirmation());
}

#[test]
fn frame_threshold_is_exclusive() {
    // 120 s at 30 fps is exactly 3600 frames
    let at_limit = request_size(None, Some("2:00"), probed(Some(600.0), Some(30.0)));
    assert!(!at_limit.needs_confirmation());

    let over_limit = request_size(None, Some("2:01"), probed(Some(600.0), Some(30.0)));
    assert!(over_limit.needs_confirmation());
}

#[test]
fn frame_threshold_applies_to_the_rounded_estimate() {
    // 120 s at these rates is about 3600.4 and 3600.6 frames
    let rounds_to_limit = size(Some(120.0), Some(3600.4 / 120.0));
    assert_eq!(rounds_to_limit.estimated_frames(), Some(MAX_FRAMES));
    assert!(!rounds_to_limit.needs_confirmation());
    assert!(rounds_to_limit.to_string().starts_with("~3600 frames"));

    let rounds_over_limit = size(Some(120.0), Some(3600.6 / 120.0));
    assert_eq!(rounds_over_limit.estimated_frames(), Some(MAX_FRAMES + 1));
    assert!(rounds_over_limit.needs_confirmation());
}

#[test]
fn high_frame_rate_lowers_the_span_limit() {
    // 90 s at 60 fps is 5400 frames, over the limit despite being under 120 s
    let request = request_size(None, Some("1:30"), probed(Some(600.0), Some(60.0)));
    assert!(request.needs_confirmation());
}

#[test]
fn start_and_end_define_the_span() {
    let request = request_size(Some("1:00"), Some("4:00"), probed(Some(600.0), Some(30.0)));
    assert_eq!(request.span_seconds, Some(180.0));
}

#[test]
fn start_without_end_runs_to_duration() {
    let request = request_size(Some("9:00"), None, probed(Some(600.0), Some(30.0)));
    assert_eq!(request.span_seconds, Some(60.0));
}

#[test]
fn end_past_duration_is_capped() {
    let request = request_size(None, Some("10:00"), probed(Some(60.0), Some(30.0)));
    assert_eq!(request.span_seconds, Some(60.0));
}

#[test]
fn without_fps_span_threshold_applies() {
    assert!(!request_size(None, Some("2:00"), None).needs_confirmation());
    assert!(request_size(None, Some("2:01"), None).needs_confirmation());
}

#[test]
fn probed_duration_without_fps_uses_span_threshold() {
    let request = request_size(None, None, probed(Some(300.0), None));
    assert_eq!(request, size(Some(300.0), None));
    assert!(request.needs_confirmation());
}

#[test]
fn no_end_and_no_probe_has_unknown_span() {
    for request in [
        request_size(Some("1:00"), None, None),
        request_size(None, None, None),
    ] {
        assert_eq!(request, size(None, None));
        assert!(!request.needs_confirmation());
    }
}

#[test]
fn unparseable_timestamp_has_unknown_span() {
    let info = probed(Some(3600.0), Some(30.0));
    for request in [
        request_size(Some("500ms"), None, info),
        request_size(None, Some("5m"), info),
    ] {
        assert_eq!(request.span_seconds, None);
        assert!(!request.needs_confirmation());
    }
}

#[test]
fn end_before_start_is_empty() {
    let request = request_size(Some("5:00"), Some("1:00"), probed(Some(600.0), Some(30.0)));
    assert_eq!(request.span_seconds, Some(0.0));
    assert!(!request.needs_confirmation());
}

#[test]
fn estimated_frames_rounds() {
    let request = size(Some(180.0), Some(NTSC_FPS));
    assert_eq!(request.estimated_frames(), Some(5395));
}

#[test]
fn estimated_frames_needs_span_and_fps() {
    assert_eq!(size(Some(180.0), None).estimated_frames(), None);
    assert_eq!(size(None, Some(30.0)).estimated_frames(), None);
}

#[test]
fn display_with_fps() {
    let request = size(Some(180.0), Some(30.0));
    assert_eq!(request.to_string(), "~5400 frames (3:00 at 30 fps)");
}

#[test]
fn display_with_fractional_fps() {
    let request = size(Some(180.0), Some(NTSC_FPS));
    assert_eq!(request.to_string(), "~5395 frames (3:00 at 29.97 fps)");
}

#[test]
fn display_without_fps() {
    let request = size(Some(3725.0), None);
    assert_eq!(request.to_string(), "a 1:02:05 span");
}

#[test]
fn display_without_span() {
    let request = size(None, Some(30.0));
    assert_eq!(request.to_string(), "an unknown number of frames");
}
