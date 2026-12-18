use std::path::Path;

use super::*;

#[test]
fn missing_source_fails_without_starting_ffmpeg() {
    let request = JobRequest {
        ffmpeg: "ffmpeg-that-is-never-run".into(),
        source: Path::new("no-such-video.mp4").into(),
        out_file: "no-such-video.pdf".into(),
        options: ExtractOptions::default(),
        size: RequestSize::new(&ExtractOptions::default(), None),
    };
    let cancel = AtomicBool::new(false);

    let result = run(&request, &cancel, &|_| {});
    assert!(
        matches!(&result, JobResult::Failed(err) if err.message.starts_with("source video does not exist")),
        "{result:?}"
    );
}
