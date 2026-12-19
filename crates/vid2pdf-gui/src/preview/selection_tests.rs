use super::*;

/// A 20 s video at 30 fps, as a selection spanning the whole video.
fn selection() -> Selection {
    Selection::new(20.0, Some(30.0))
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
