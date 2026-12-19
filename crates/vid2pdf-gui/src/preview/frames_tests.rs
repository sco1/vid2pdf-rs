use super::*;
use crate::test_util::assert_close;

/// NTSC video's frame rate, about 29.97 fps.
const NTSC_FPS: f64 = 30000.0 / 1001.0;

#[test]
fn last_frame_is_one_frame_before_the_end() {
    assert_close!(last_frame_time(10.0, Some(25.0)), 9.96, 1e-9);
    assert_eq!(last_frame_time(10.0, None), 10.0);
    assert_eq!(last_frame_time(0.01, Some(25.0)), 0.0);
}

#[test]
fn steps_land_on_frames() {
    let mut position = 0.0;
    for _ in 0..1000 {
        position = step_frames(position, NTSC_FPS, 1);
    }
    assert_close!(position, 1000.0 / NTSC_FPS, 1e-9);

    // A seek time rounded down to the millisecond still steps from its own frame
    let rounded = parse_timestamp(&format_timestamp(31.0 / NTSC_FPS)).unwrap();
    assert_close!(step_frames(rounded, NTSC_FPS, 1), 32.0 / NTSC_FPS, 1e-9);
}

#[test]
fn steps_back_stop_at_zero() {
    assert_eq!(step_frames(0.0, 30.0, -1), 0.0);
    assert_close!(step_frames(1.0, 30.0, -1), 29.0 / 30.0, 1e-9);
}

/// The time of frame `index` at 29.97 fps, as a field would store it.
fn ntsc_field_time(index: f64) -> f64 {
    snap(index / NTSC_FPS, 100.0)
}

#[test]
fn frame_index_matches_ffmpeg_seeking() {
    // Exact frame times, and frame times rounded down to the millisecond, are that frame
    assert_eq!(frame_index(60.0 / NTSC_FPS, NTSC_FPS), 60.0);
    assert_eq!(frame_index(ntsc_field_time(61.0), NTSC_FPS), 61.0);
    // A time just past a frame belongs to the next one
    assert_eq!(frame_index(2.010, NTSC_FPS), 61.0);
    assert_eq!(frame_index(0.0, NTSC_FPS), 0.0);
}

#[test]
fn steps_from_between_frames_move_one_frame() {
    // 2.010 s shows frame 61, so one step on shows frame 62, and one step back frame 60
    assert_eq!(frame_index(step_frames(2.010, NTSC_FPS, 1), NTSC_FPS), 62.0);
    assert_eq!(
        frame_index(step_frames(2.010, NTSC_FPS, -1), NTSC_FPS),
        60.0
    );
}

#[test]
fn last_included_frame_is_before_the_end_time() {
    // Measured with ffmpeg 9.0.1: start frame 30, end at frame N extracts frames 30 to N - 1
    let start = ntsc_field_time(30.0);
    for (end_frame, last_frame) in [(60.0, 59.0), (61.0, 60.0), (331.0, 330.0)] {
        let last = last_included_time(start, ntsc_field_time(end_frame), NTSC_FPS);
        assert_eq!(
            frame_index(last, NTSC_FPS),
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
    let last = last_included_time(1.0, 2.010, NTSC_FPS);
    assert_eq!(frame_index(last, NTSC_FPS), 60.0);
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
