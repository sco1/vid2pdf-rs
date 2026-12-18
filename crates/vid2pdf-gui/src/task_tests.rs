use std::time::{Duration, Instant};

use super::*;

#[test]
fn result_is_returned_once_sent() {
    let (task, sender) = Task::pending();
    assert_eq!(task.poll(), None, "still running");

    sender.send(7).unwrap();
    assert_eq!(task.poll(), Some(Ok(7)));
}

#[test]
fn ending_without_result_is_a_panic() {
    let (task, sender) = Task::<u8>::pending();
    drop(sender);
    assert_eq!(task.poll(), Some(Err(Panicked)));
}

#[test]
fn spawned_work_delivers_its_result() {
    let task = Task::spawn(&egui::Context::default(), || 7);

    let deadline = Instant::now() + Duration::from_secs(10);
    let result = loop {
        if let Some(result) = task.poll() {
            break result;
        }
        assert!(Instant::now() < deadline, "work did not finish");
        thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(result, Ok(7));
}
