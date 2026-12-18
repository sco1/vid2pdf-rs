use super::*;

#[test]
fn last_frame_is_one_frame_before_the_end() {
    assert!((last_frame_time(10.0, Some(25.0)) - 9.96).abs() < 1e-9);
    assert_eq!(last_frame_time(10.0, None), 10.0);
    assert_eq!(last_frame_time(0.01, Some(25.0)), 0.0);
}

#[test]
fn steps_land_on_frames() {
    let fps = 30000.0 / 1001.0;
    let mut position = 0.0;
    for _ in 0..1000 {
        position = step_frames(position, fps, 1);
    }
    assert!((position - 1000.0 / fps).abs() < 1e-9, "{position}");

    // A seek time rounded down to the millisecond still steps from its own frame
    let rounded = parse_timestamp(&format_timestamp(31.0 / fps)).unwrap();
    assert!((step_frames(rounded, fps, 1) - 32.0 / fps).abs() < 1e-9);
}

#[test]
fn steps_back_stop_at_zero() {
    assert_eq!(step_frames(0.0, 30.0, -1), 0.0);
    assert!((step_frames(1.0, 30.0, -1) - 29.0 / 30.0).abs() < 1e-9);
}

/// The time of frame `index` at 29.97 fps, as a field would store it.
fn ntsc_field_time(index: f64) -> f64 {
    snap(index * 1001.0 / 30000.0, 100.0)
}

#[test]
fn frame_index_matches_ffmpeg_seeking() {
    let fps = 30000.0 / 1001.0;
    // Exact frame times, and frame times rounded down to the millisecond, are that frame
    assert_eq!(frame_index(60.0 * 1001.0 / 30000.0, fps), 60.0);
    assert_eq!(frame_index(ntsc_field_time(61.0), fps), 61.0);
    // A time just past a frame belongs to the next one
    assert_eq!(frame_index(2.010, fps), 61.0);
    assert_eq!(frame_index(0.0, fps), 0.0);
}

#[test]
fn steps_from_between_frames_move_one_frame() {
    let fps = 30000.0 / 1001.0;
    // 2.010 s shows frame 61, so one step on shows frame 62, and one step back frame 60
    assert_eq!(frame_index(step_frames(2.010, fps, 1), fps), 62.0);
    assert_eq!(frame_index(step_frames(2.010, fps, -1), fps), 60.0);
}

#[test]
fn last_included_frame_is_before_the_end_time() {
    // Measured with ffmpeg 9.0.1: start frame 30, end at frame N extracts frames 30 to N - 1
    let fps = 30000.0 / 1001.0;
    let start = ntsc_field_time(30.0);
    for (end_frame, last_frame) in [(60.0, 59.0), (61.0, 60.0), (331.0, 330.0)] {
        let last = last_included_time(start, ntsc_field_time(end_frame), fps);
        assert_eq!(
            frame_index(last, fps),
            last_frame,
            "end at frame {end_frame}"
        );
    }

    // At 25 fps, end 0:05.480 (frame 137) extracts up to frame 136
    assert_eq!(
        frame_index(last_included_time(4.0, 5.48, 25.0), 25.0),
        136.0
    );
}

#[test]
fn last_included_frame_between_frames() {
    // An end time between frames 60 and 61 still extracts frame 60
    let fps = 30000.0 / 1001.0;
    let last = last_included_time(1.0, 2.010, fps);
    assert_eq!(frame_index(last, fps), 60.0);
}

#[test]
fn last_included_frame_is_never_before_the_first() {
    assert_eq!(last_included_time(1.0, 1.0, 25.0), 1.0);
}

#[test]
fn frames_fit_the_area_keeping_aspect_ratio() {
    let area = egui::vec2(560.0, 240.0);
    let cases = [
        ((960.0, 540.0), (426.667, 240.0)),
        ((540.0, 960.0), (135.0, 240.0)),
        ((1000.0, 100.0), (560.0, 56.0)),
        ((0.0, 0.0), (0.0, 0.0)),
    ];
    for ((width, height), (fit_width, fit_height)) in cases {
        let fitted = fit_size(egui::vec2(width, height), area);
        let expected = egui::vec2(fit_width, fit_height);
        assert!(
            (fitted - expected).length() < 1e-3,
            "{width}x{height}: {fitted:?}"
        );
    }
}

#[test]
fn missing_frame_has_a_short_message() {
    let (message, details) = describe_error(Error::NoFramesExtracted {
        stderr: "detail".into(),
    });
    assert_eq!(message, "No frame at this time");
    assert_eq!(details, "detail");
}

#[test]
fn png_frames_decode_to_their_size() {
    let mut png = Vec::new();
    image::RgbImage::new(4, 2)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    assert_eq!(decode_png(&png).unwrap().resolution(), [4, 2]);
}

#[test]
fn invalid_png_is_reported() {
    let (message, _) = decode_png(b"not a png").unwrap_err();
    assert_eq!(message, "The preview frame could not be decoded");
}

/// A 20 s video at 30 fps, as a selection spanning the whole video.
fn selection() -> Selection {
    Selection::new(20.0, Some(30.0))
}

#[test]
fn snap_rounds_down_to_what_a_field_stores() {
    let snapped = snap(31.0 / 30.0, 20.0);
    assert_eq!(snapped, parse_timestamp("0:01.033").unwrap());
    assert_eq!(snap(0.0, 20.0), 0.0);
}

#[test]
fn snap_keeps_the_end_of_the_video_exactly() {
    assert_eq!(snap(20.0, 20.0), 20.0);
    assert_eq!(snap(25.0, 20.0), 20.0);
    assert_eq!(snap(19.9999, 20.0), parse_timestamp("0:19.999").unwrap());
}

#[test]
fn whole_video_reads_as_blank_fields() {
    let selection = selection();
    assert_eq!(selection.field_text(Handle::Start), "");
    assert_eq!(selection.field_text(Handle::End), "");
}

#[test]
fn moved_handles_write_their_fields() {
    let mut selection = selection();
    selection.set(Handle::Start, 65.5 / 10.0);
    selection.set(Handle::End, 12.0);
    assert_eq!(selection.field_text(Handle::Start), "0:06.550");
    assert_eq!(selection.field_text(Handle::End), "0:12.000");
}

#[test]
fn written_fields_read_back_without_moving_the_handles() {
    let mut selection = selection();
    selection.set(Handle::Start, 31.0 / 30.0);
    selection.set(Handle::End, 19.0 + 1.0 / 30.0);
    let (start, end) = (
        selection.field_text(Handle::Start),
        selection.field_text(Handle::End),
    );

    let before = selection.clone();
    assert_eq!(selection.follow_fields(&start, &end), None);
    assert_eq!(selection, before);
}

#[test]
fn typed_times_move_the_handles() {
    let mut selection = selection();
    assert_eq!(selection.follow_fields("1:00", ""), None, "past the end");

    assert_eq!(selection.follow_fields("5", ""), Some(Handle::Start));
    assert_eq!(selection.start, 5.0);
    assert_eq!(selection.follow_fields("5", "0:15.5"), Some(Handle::End));
    assert_eq!(selection.end, 15.5);
}

#[test]
fn clearing_a_field_returns_its_handle_to_the_video_edge() {
    let mut selection = selection();
    selection.follow_fields("5", "15");
    assert_eq!(selection.follow_fields("", "15"), Some(Handle::Start));
    assert_eq!(selection.start, 0.0);
    assert_eq!(selection.follow_fields("", ""), Some(Handle::End));
    assert_eq!(selection.end, 20.0);
}

#[test]
fn invalid_or_reversed_fields_leave_the_handles() {
    let mut selection = selection();
    selection.follow_fields("5", "15");
    let before = selection.clone();

    assert_eq!(selection.follow_fields("abc", "15"), None);
    assert_eq!(selection.follow_fields("16", "15"), None);
    assert_eq!(selection.follow_fields("15", "15"), None);
    assert_eq!(selection, before);
}

#[test]
fn handles_stay_a_frame_apart() {
    let mut selection = selection();
    selection.set(Handle::End, 10.0);
    selection.set(Handle::Start, 12.0);
    assert!(selection.start < selection.end);
    assert!(selection.end - selection.start >= 1.0 / 30.0 - 0.001);

    selection.set(Handle::End, 0.0);
    assert!(selection.end > selection.start);
}

#[test]
fn separation_without_a_frame_rate_is_a_millisecond() {
    assert_eq!(Selection::new(20.0, None).separation, 0.001);
    assert_eq!(Selection::new(0.01, Some(25.0)).separation, 0.01);
}
