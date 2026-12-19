use std::sync::mpsc::Sender;

use super::*;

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

/// A form with a source video whose probe is still running, and the sender that finishes it.
fn form_probing() -> (ConversionForm, Sender<Option<VideoInfo>>) {
    let (probe, sender) = Task::pending();
    let form = ConversionForm {
        source: Some("clip.mp4".into()),
        probe: Some(probe),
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
fn probe_that_panics_leaves_video_unprobed() {
    let (mut form, sender) = form_probing();
    drop(sender);
    form.poll_probe();
    assert!(form.probe.is_none());
    assert_eq!(form.info, None);
}
