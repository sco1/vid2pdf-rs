use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::{Parser, ValueEnum};
use vid2pdf_core::{
    Error as CoreError, ExtractOptions, Extraction, FrameFormat, Outcome, RequestSize,
    estimate_request, output_path, resolve_ffmpeg,
};

use crate::progress::{build_pdf_with_progress, extract_with_progress};

mod progress;

/// Exit code for a forced exit on a second Ctrl+C (128 + SIGINT, by shell convention).
const FORCED_EXIT_CODE: i32 = 130;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliFrameFormat {
    Png,
    Jpeg,
}

impl From<CliFrameFormat> for FrameFormat {
    fn from(f: CliFrameFormat) -> Self {
        match f {
            CliFrameFormat::Png => FrameFormat::Png,
            CliFrameFormat::Jpeg => FrameFormat::Jpeg,
        }
    }
}

impl From<FrameFormat> for CliFrameFormat {
    fn from(f: FrameFormat) -> Self {
        match f {
            FrameFormat::Png => CliFrameFormat::Png,
            FrameFormat::Jpeg => CliFrameFormat::Jpeg,
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "vid2pdf", bin_name = "vid2pdf", version, about)]
struct Cli {
    /// Source video
    source: PathBuf,

    /// Override destination directory
    #[arg(short, long, value_name = "DIRECTORY")]
    out_dir: Option<PathBuf>,

    /// Start time, as [HH:]MM:SS[.m...] or S+[.m...] (omit for video start)
    #[arg(short, long)]
    start: Option<String>,

    /// End time, as [HH:]MM:SS[.m...] or S+[.m...] (omit for video end)
    #[arg(short, long)]
    end: Option<String>,

    /// Intermediate frame format
    #[arg(short = 'f', long, value_enum, default_value_t = FrameFormat::default().into())]
    frame_type: CliFrameFormat,

    /// ffmpeg location: the executable, its directory, or ffmpeg's base directory
    #[arg(long, value_name = "PATH")]
    ffmpeg_path: Option<PathBuf>,

    /// Skip the confirmation prompt for long clips
    #[arg(short = 'y', long)]
    yes: bool,
}

/// Ask the user to confirm a large request on the terminal.
///
/// Fails without prompting if stdin is not a terminal, so scripts do not block waiting for input.
fn confirm_large_request(request: &RequestSize) -> Result<()> {
    ensure!(
        io::stdin().is_terminal(),
        "this will extract {request}; rerun with --yes to proceed"
    );
    eprint!("This will extract {request}. Continue? [y/N] ");
    io::stderr().flush()?;

    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .context("failed to read confirmation")?;
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => bail!("cancelled"),
    }
}

/// Append ffmpeg's error output to a [`CoreError::NoFramesExtracted`] error.
///
/// Core omits ffmpeg's output from this error's message because it is often verbose, but it is the
/// only clue when no frames were written for a reason other than the start and end times, e.g. an
/// invalid timestamp or a source that is not a video. Other errors are returned unchanged.
fn with_ffmpeg_output(err: anyhow::Error) -> anyhow::Error {
    match err.downcast_ref::<CoreError>() {
        Some(CoreError::NoFramesExtracted { stderr }) if !stderr.is_empty() => {
            anyhow!("{err}\n\nffmpeg output:\n{stderr}")
        }
        _ => err,
    }
}

/// Install a Ctrl+C handler and return the cancellation flag it sets.
///
/// The first Ctrl+C requests cancellation so in-progress work can stop and clean up its temporary
/// frames; a second Ctrl+C exits immediately.
fn install_interrupt_handler() -> Result<Arc<AtomicBool>> {
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);

    ctrlc::set_handler(move || {
        if flag.swap(true, Ordering::Relaxed) {
            process::exit(FORCED_EXIT_CODE);
        }
        eprintln!("\nCancelling, press Ctrl+C again to exit immediately");
    })
    .context("failed to install Ctrl+C handler")?;

    Ok(cancel)
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok(); // Preserve any exisiting env var
    let cli = Cli::parse();

    ensure!(
        cli.source.is_file(),
        "source video does not exist: '{}'",
        cli.source.display()
    );
    if let Some(dir) = &cli.out_dir {
        ensure!(
            dir.is_dir(),
            "output directory does not exist: '{}'",
            dir.display()
        );
    }
    let out_file = output_path(&cli.source, cli.out_dir.as_deref())?;

    let ffmpeg = resolve_ffmpeg(cli.ffmpeg_path.as_deref())?;
    let opts = ExtractOptions {
        start: cli.start,
        end: cli.end,
        format: cli.frame_type.into(),
    };

    // Prompt before installing the Ctrl+C handler, so Ctrl+C at the prompt exits normally
    let size = estimate_request(&ffmpeg, &cli.source, &opts);
    if !cli.yes && size.needs_confirmation() {
        confirm_large_request(&size)?;
    }

    let cancel = install_interrupt_handler()?;

    let extraction = extract_with_progress(
        &ffmpeg,
        &cli.source,
        &opts,
        size.estimated_frames(),
        &cancel,
    )
    .map_err(with_ffmpeg_output)?;
    let frames = match extraction {
        Extraction::Complete(frames) => frames,
        Extraction::Cancelled => bail!("cancelled during frame extraction"),
    };
    println!("Extracted {} frames", frames.paths().len());

    let outcome = build_pdf_with_progress(&frames, &out_file, &cancel)?;

    frames.close()?;
    match outcome {
        Outcome::Written => println!("Wrote '{}'", out_file.display()),
        Outcome::Cancelled => bail!("cancelled during PDF generation"),
    }

    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
