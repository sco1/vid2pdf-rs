use super::*;
use crate::test_util::touch;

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
