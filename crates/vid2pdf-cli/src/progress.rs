//! Progress display for the CLI's long-running steps.

use std::{path::Path, sync::atomic::AtomicBool, time::Duration};

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use vid2pdf_core::{ExtractOptions, Extraction, Frames, Outcome, build_pdf, extract_frames};

/// Progress bar layout for a known number of frames or pages.
const BAR_TEMPLATE: &str =
    "{prefix} [{elapsed_precise}] {wide_bar} {pos}/{len} ({percent}%) ETA {eta}";

/// Spinner layout while extracting an unknown number of frames.
const EXTRACT_SPINNER_TEMPLATE: &str = "{spinner} {prefix}: {pos} frames [{elapsed_precise}]";

/// Spinner layout while the finished PDF is serialized, which reports no intermediate progress.
const SERIALIZE_TEMPLATE: &str = "{spinner} {msg} [{elapsed_precise}]";

/// Spinner redraw interval.
const SPINNER_TICK: Duration = Duration::from_millis(100);

/// Extract frames, displaying progress on stderr.
///
/// Shows a bar if the frame count could be estimated, otherwise a spinner with a running count. The
/// bar's length is raised if ffmpeg extracts more frames than estimated. Nothing is drawn if stderr
/// is not a terminal.
pub(crate) fn extract_with_progress(
    ffmpeg: &Path,
    source: &Path,
    opts: &ExtractOptions,
    estimated_frames: Option<u64>,
    cancel: &AtomicBool,
) -> Result<Extraction> {
    let bar = match estimated_frames {
        Some(total) => {
            ProgressBar::new(total).with_style(ProgressStyle::with_template(BAR_TEMPLATE)?)
        }
        None => {
            let spinner = ProgressBar::new_spinner()
                .with_style(ProgressStyle::with_template(EXTRACT_SPINNER_TEMPLATE)?);
            spinner.enable_steady_tick(SPINNER_TICK);
            spinner
        }
    }
    .with_prefix("Extracting");

    let mut report = |frames: u64| {
        if bar.length().is_some_and(|len| frames > len) {
            bar.set_length(frames);
        }
        bar.set_position(frames);
    };
    let extraction = extract_frames(ffmpeg, source, opts, Some(cancel), Some(&mut report));

    bar.finish_and_clear();
    Ok(extraction?)
}

/// Build the PDF, displaying progress on stderr.
///
/// A bar tracks pages as they are added, then switches to a spinner while the PDF is serialized.
/// Nothing is drawn if stderr is not a terminal.
pub(crate) fn build_pdf_with_progress(
    frames: &Frames,
    out_file: &Path,
    cancel: &AtomicBool,
) -> Result<Outcome> {
    let total = frames.paths().len() as u64;
    let bar = ProgressBar::new(total)
        .with_style(ProgressStyle::with_template(BAR_TEMPLATE)?)
        .with_prefix("Building PDF");
    let serialize_style = ProgressStyle::with_template(SERIALIZE_TEMPLATE)?;

    let mut report = |done: usize, total: usize| {
        bar.set_position(done as u64);
        if done == total {
            bar.set_style(serialize_style.clone());
            bar.set_message("Writing PDF");
            bar.enable_steady_tick(SPINNER_TICK);
        }
    };
    let outcome = build_pdf(frames, out_file, Some(cancel), Some(&mut report));

    bar.finish_and_clear();
    Ok(outcome?)
}
