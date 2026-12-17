use super::*;

#[test]
fn blank_times_are_valid() {
    assert_eq!(time_error("", ""), None);
    assert_eq!(time_error("  ", "\t"), None);
}

#[test]
fn supported_forms_are_valid() {
    assert_eq!(time_error("1:05.5", "01:00:05"), None);
    assert_eq!(time_error("65.5", ""), None);
    assert_eq!(time_error("", "90"), None);
}

#[test]
fn unsupported_forms_are_rejected() {
    assert_eq!(time_error("500ms", ""), Some(TIME_FORMAT_ERROR));
    assert_eq!(time_error("", "1:75"), Some(TIME_FORMAT_ERROR));
}

#[test]
fn end_must_follow_start() {
    assert_eq!(time_error("2:00", "1:00"), Some("End must be after Start"));
    assert_eq!(time_error("1:00", "60"), Some("End must be after Start"));
    assert_eq!(time_error("1:00", "1:00.5"), None);
}

#[test]
fn options_trim_times_and_treat_blank_as_unset() {
    let form = ConversionForm {
        start: " 1:00 ".into(),
        end: "   ".into(),
        format: FrameFormat::Png,
        ..Default::default()
    };
    assert_eq!(
        form.options(),
        ExtractOptions {
            start: Some("1:00".into()),
            end: None,
            format: FrameFormat::Png,
        }
    );
}

#[test]
fn durations_format_as_clock_time() {
    assert_eq!(format_duration(65.4), "1:05");
    assert_eq!(format_duration(3605.0), "1:00:05");
    assert_eq!(format_duration(0.0), "0:00");
}

/// A form with a source video whose probe is still running, and the sender that finishes it.
fn form_probing() -> (ConversionForm, mpsc::Sender<Option<VideoInfo>>) {
    let (sender, receiver) = mpsc::channel();
    let form = ConversionForm {
        source: Some("clip.mp4".into()),
        probe: Some(receiver),
        ..Default::default()
    };
    (form, sender)
}

#[test]
fn no_request_while_probing() {
    let (mut form, sender) = form_probing();
    assert!(form.request(Path::new("ffmpeg")).is_none());

    form.poll_probe();
    assert!(form.probe.is_some(), "probe still running");

    sender.send(None).unwrap();
    form.poll_probe();
    assert!(form.probe.is_none());
    assert!(form.request(Path::new("ffmpeg")).is_some());
}

#[test]
fn probe_that_stops_without_result_leaves_video_unprobed() {
    let (mut form, sender) = form_probing();
    drop(sender);
    form.poll_probe();
    assert!(form.probe.is_none());
    assert_eq!(form.info, None);
}
