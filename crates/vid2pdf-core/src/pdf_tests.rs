use std::fs;

use super::*;

const TOLERANCE: f32 = 1e-3;

fn assert_placement(actual: Placement, expected: Placement) {
    let pairs = [
        ("x", actual.x, expected.x),
        ("y", actual.y, expected.y),
        ("width", actual.width, expected.width),
        ("height", actual.height, expected.height),
    ];
    for (field, a, e) in pairs {
        assert!(
            (a - e).abs() < TOLERANCE,
            "{field}: expected {e}, got {a} (actual: {actual:?})"
        );
    }
}

#[test]
fn a4_landscape_dimensions() {
    assert!((A4_LANDSCAPE_WIDTH - 841.8898).abs() < TOLERANCE);
    assert!((A4_LANDSCAPE_HEIGHT - 595.2756).abs() < TOLERANCE);
}

#[test]
fn wide_frame_fills_width_with_vertical_margins() {
    let placement = fit_to_page(1920, 1080, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT);

    let height = 1080.0 * A4_LANDSCAPE_WIDTH / 1920.0;
    let expected = Placement {
        x: 0.0,
        y: (A4_LANDSCAPE_HEIGHT - height) / 2.0,
        width: A4_LANDSCAPE_WIDTH,
        height,
    };
    assert_placement(placement, expected);
}

#[test]
fn narrow_frame_fills_height_with_horizontal_margins() {
    let placement = fit_to_page(1440, 1080, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT);

    let width = 1440.0 * A4_LANDSCAPE_HEIGHT / 1080.0;
    let expected = Placement {
        x: (A4_LANDSCAPE_WIDTH - width) / 2.0,
        y: 0.0,
        width,
        height: A4_LANDSCAPE_HEIGHT,
    };
    assert_placement(placement, expected);
}

#[test]
fn matching_aspect_ratio_fills_page() {
    let placement = fit_to_page(2970, 2100, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT);

    let expected = Placement {
        x: 0.0,
        y: 0.0,
        width: A4_LANDSCAPE_WIDTH,
        height: A4_LANDSCAPE_HEIGHT,
    };
    assert_placement(placement, expected);
}

#[test]
fn small_frame_is_scaled_up() {
    let placement = fit_to_page(160, 90, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT);

    assert!((placement.width - A4_LANDSCAPE_WIDTH).abs() < TOLERANCE);
    assert!(placement.height > 90.0);
}

#[test]
fn load_frame_missing_file_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.jpg");

    let err = load_frame(&path, FrameFormat::Jpeg).unwrap_err();
    assert!(err.to_string().contains("failed to read frame"), "{err:#}");
}

#[test]
fn load_frame_invalid_image_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frame_00001.png");
    fs::write(&path, b"not an image").unwrap();

    for format in [FrameFormat::Png, FrameFormat::Jpeg] {
        let err = load_frame(&path, format).unwrap_err();
        assert!(err.to_string().contains("failed to load frame"), "{err:#}");
    }
}
