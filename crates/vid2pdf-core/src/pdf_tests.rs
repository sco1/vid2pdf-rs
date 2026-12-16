use std::fs;

use super::*;
use crate::temp_dir::NeighborTempDir;

const TOLERANCE: f32 = 1e-3;

/// Directory holding the single-frame JPEG and PNG fixtures.
const FIXTURE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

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
    assert!(
        matches!(&err, Error::FrameRead { path: p, .. } if *p == path),
        "{err:?}"
    );
}

#[test]
fn load_frame_invalid_image_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frame_00001.png");
    fs::write(&path, b"not an image").unwrap();

    for format in [FrameFormat::Png, FrameFormat::Jpeg] {
        let err = load_frame(&path, format).unwrap_err();
        assert!(
            matches!(&err, Error::FrameDecode { path: p, .. } if *p == path),
            "{err:?}"
        );
    }
}

#[test]
fn output_path_defaults_to_source_directory() {
    let path = output_path(Path::new("videos/clip.mp4"), None).unwrap();
    assert_eq!(path, Path::new("videos/clip.pdf"));
}

#[test]
fn output_path_bare_file_name_stays_relative() {
    let path = output_path(Path::new("clip.mp4"), None).unwrap();
    assert_eq!(path, Path::new("clip.pdf"));
}

#[test]
fn output_path_keeps_inner_dots() {
    let path = output_path(Path::new("videos/my.talk.v2.mp4"), None).unwrap();
    assert_eq!(path, Path::new("videos/my.talk.v2.pdf"));
}

#[test]
fn output_path_uses_out_dir_override() {
    let path = output_path(Path::new("videos/clip.mp4"), Some(Path::new("out"))).unwrap();
    assert_eq!(path, Path::new("out/clip.pdf"));
}

#[test]
fn output_path_without_file_name_errors() {
    let err = output_path(Path::new(".."), None).unwrap_err();
    assert!(
        matches!(&err, Error::NoFileName(p) if p == Path::new("..")),
        "{err:?}"
    );
}

/// Build `count` frames in a temporary directory inside `work_dir` by copying the fixture frame.
fn fixture_frames(work_dir: &Path, format: FrameFormat, count: usize) -> Frames {
    let ext = format.extension();
    let fixture = Path::new(FIXTURE_DIR).join(format!("frame.{ext}"));

    let dir = NeighborTempDir::create_beside(&work_dir.join("clip.mp4")).unwrap();
    let paths = (1..=count)
        .map(|i| {
            let path = dir.path().join(format!("frame_{i:05}.{ext}"));
            fs::copy(&fixture, &path).unwrap();
            path
        })
        .collect();

    Frames::from_parts(dir, paths, format)
}

/// Assert that `pdf` has `expected_pages` pages, each sized as A4 landscape.
fn assert_a4_pages(pdf: &Path, expected_pages: usize) {
    let doc = lopdf::Document::load(pdf).unwrap();
    let pages = doc.get_pages();
    assert_eq!(pages.len(), expected_pages);

    for page_id in pages.values() {
        let media_box = doc
            .get_dictionary(*page_id)
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap();
        let dims: Vec<f32> = media_box.iter().map(|v| v.as_float().unwrap()).collect();
        let expected = [0.0, 0.0, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT];

        assert_eq!(dims.len(), expected.len(), "MediaBox: {dims:?}");
        for (actual, expected) in dims.iter().zip(expected) {
            assert!((actual - expected).abs() < TOLERANCE, "MediaBox: {dims:?}");
        }
    }
}

#[test]
fn build_pdf_jpeg_frames() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Jpeg, 3);
    let out_file = work_dir.path().join("clip.pdf");

    let outcome = build_pdf(&frames, &out_file, None, None).unwrap();

    assert_eq!(outcome, Outcome::Written);
    assert_a4_pages(&out_file, 3);
}

#[test]
fn build_pdf_png_frames() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Png, 3);
    let out_file = work_dir.path().join("clip.pdf");

    let outcome = build_pdf(&frames, &out_file, None, None).unwrap();

    assert_eq!(outcome, Outcome::Written);
    assert_a4_pages(&out_file, 3);
}

#[test]
fn build_pdf_reports_progress_per_page() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Jpeg, 3);
    let out_file = work_dir.path().join("clip.pdf");

    let mut calls = Vec::new();
    let mut record = |done: usize, total: usize| calls.push((done, total));
    build_pdf(&frames, &out_file, None, Some(&mut record)).unwrap();

    assert_eq!(calls, [(1, 3), (2, 3), (3, 3)]);
}

#[test]
fn build_pdf_cancelled_writes_nothing() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Jpeg, 3);
    let out_file = work_dir.path().join("clip.pdf");
    let cancel = AtomicBool::new(true);

    let outcome = build_pdf(&frames, &out_file, Some(&cancel), None).unwrap();

    assert_eq!(outcome, Outcome::Cancelled);
    assert!(!out_file.exists());
}

#[test]
fn build_pdf_replaces_existing_file() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Jpeg, 2);
    let out_file = work_dir.path().join("clip.pdf");
    fs::write(&out_file, b"stale").unwrap();

    build_pdf(&frames, &out_file, None, None).unwrap();

    assert_a4_pages(&out_file, 2);
}

#[test]
fn build_pdf_missing_output_directory_errors() {
    let work_dir = tempfile::tempdir().unwrap();
    let frames = fixture_frames(work_dir.path(), FrameFormat::Jpeg, 1);
    let out_file = work_dir.path().join("missing").join("clip.pdf");

    let err = build_pdf(&frames, &out_file, None, None).unwrap_err();

    assert!(
        matches!(&err, Error::PdfWrite { path, .. } if *path == out_file),
        "{err:?}"
    );
}
