use super::*;

#[test]
fn progress_frame_count() {
    assert_eq!(parse_progress_frame("frame=90"), Some(90));
    assert_eq!(parse_progress_frame("frame=0\r"), Some(0));
}

#[test]
fn other_progress_keys_are_ignored() {
    for line in [
        "fps=0.00",
        "out_time=00:00:03.000000",
        "progress=end",
        "drop_frames=0",
        "",
    ] {
        assert_eq!(parse_progress_frame(line), None, "{line}");
    }
}

#[test]
fn malformed_frame_count_is_ignored() {
    for line in ["frame=", "frame=N/A", "frame=-1", "frame=1.5"] {
        assert_eq!(parse_progress_frame(line), None, "{line}");
    }
}

#[test]
fn frame_number_from_file_name() {
    assert_eq!(frame_number(Path::new("dir/frame_00012.jpg")), Some(12));
    assert_eq!(frame_number(Path::new("frame_100000.png")), Some(100_000));
}

#[test]
fn frame_number_rejects_other_names() {
    for name in [
        "other.jpg",
        "frame_.jpg",
        "frame_abc.jpg",
        "frames_00001.jpg",
    ] {
        assert_eq!(frame_number(Path::new(name)), None, "{name}");
    }
}

#[test]
fn frames_sort_numerically_past_five_digits() {
    let mut paths: Vec<PathBuf> = ["frame_100000.jpg", "frame_99999.jpg", "frame_00001.jpg"]
        .map(PathBuf::from)
        .into();
    sort_frames(&mut paths);

    let expected: Vec<PathBuf> = ["frame_00001.jpg", "frame_99999.jpg", "frame_100000.jpg"]
        .map(PathBuf::from)
        .into();
    assert_eq!(paths, expected);
}

/// Create an empty file at `path`, including its parent directories.
fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"").unwrap();
}

#[test]
fn location_candidates_order() {
    let location = Path::new("ffmpeg_root");
    assert_eq!(
        location_candidates(location),
        [
            location.to_path_buf(),
            location.join(FFMPEG_BIN),
            location.join("bin").join(FFMPEG_BIN),
        ]
    );
}

#[test]
fn every_location_form_finds_the_executable() {
    let root = tempfile::tempdir().unwrap();
    let exe = root.path().join("bin").join(FFMPEG_BIN);
    touch(&exe);

    for location in [
        exe.clone(),
        root.path().join("bin"),
        root.path().to_path_buf(),
    ] {
        let found = first_working(location_candidates(&location), |_| true);
        assert_eq!(found.as_ref(), Some(&exe), "{}", location.display());
    }
}

#[test]
fn location_without_executable_finds_nothing() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        first_working(location_candidates(root.path()), |_| true),
        None
    );
}

#[test]
fn first_working_skips_candidates_that_do_not_run() {
    let root = tempfile::tempdir().unwrap();
    let broken = root.path().join("a").join(FFMPEG_BIN);
    let working = root.path().join("b").join(FFMPEG_BIN);
    touch(&broken);
    touch(&working);

    let found = first_working([broken.clone(), working.clone()], |path| path != broken);
    assert_eq!(found, Some(working));
}

#[test]
fn path_candidates_follow_path_order() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    touch(&first.path().join(FFMPEG_BIN));
    touch(&second.path().join(FFMPEG_BIN));

    let path_var = env::join_paths([first.path(), second.path()]).unwrap();
    let candidates = path_candidates(Some(&path_var));
    assert_eq!(
        candidates,
        [
            first.path().join(FFMPEG_BIN),
            second.path().join(FFMPEG_BIN)
        ]
    );
    assert_eq!(
        first_working(candidates, |_| true),
        Some(first.path().join(FFMPEG_BIN))
    );
}

#[test]
fn path_candidates_skip_empty_entries() {
    let dir = tempfile::tempdir().unwrap();
    let mut path_var = env::join_paths([dir.path()]).unwrap();
    // Empty entries surround the real one, e.g. a leading or doubled separator
    let separator = if cfg!(windows) { ";" } else { ":" };
    path_var = [separator, path_var.to_str().unwrap(), separator, separator]
        .concat()
        .into();

    assert_eq!(
        path_candidates(Some(&path_var)),
        [dir.path().join(FFMPEG_BIN)]
    );
}

#[test]
fn missing_path_has_no_candidates() {
    assert!(path_candidates(None).is_empty());
}

#[test]
fn source_that_is_not_a_file_fails_before_launching_ffmpeg() {
    let dir = tempfile::tempdir().unwrap();
    let ffmpeg = dir.path().join("no-such-ffmpeg");
    let folder = dir.path().join("videos");
    fs::create_dir(&folder).unwrap();

    for source in [dir.path().join("missing.mp4"), folder.clone()] {
        let err =
            extract_frames(&ffmpeg, &source, &ExtractOptions::default(), None, None).unwrap_err();
        assert!(
            matches!(&err, Error::SourceNotFound(path) if *path == source),
            "{err:?}"
        );
    }

    // No temporary frame directory was created beside either source
    let entries: Vec<PathBuf> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries, [folder]);
}
