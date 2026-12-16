use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, ValueEnum};
use vid2pdf_core::{
    ExtractOptions, FrameFormat, LargeRequest, Outcome, SizeCheck, build_pdf, check_request,
    extract_frames, output_path, resolve_ffmpeg,
};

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

#[derive(Debug, Parser)]
#[command(name = "vid2pdf", version, about)]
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
    #[arg(short = 'f', long, value_enum, default_value_t = CliFrameFormat::Jpeg)]
    frame_type: CliFrameFormat,

    /// ffmpeg directory override
    #[arg(long, value_name = "PATH")]
    ffmpeg_path: Option<PathBuf>,

    /// Skip the confirmation prompt for long clips
    #[arg(short = 'y', long)]
    yes: bool,
}

/// Ask the user to confirm a large request on the terminal.
///
/// Fails without prompting if stdin is not a terminal, so scripts do not block waiting for input.
fn confirm_large_request(request: &LargeRequest) -> Result<()> {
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
        "Source video does not exist: '{}'",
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
    if !cli.yes
        && let SizeCheck::Confirm(request) = check_request(&ffmpeg, &cli.source, &opts)
    {
        confirm_large_request(&request)?;
    }

    let cancel = install_interrupt_handler()?;

    // Ctrl+C also reaches ffmpeg, which then exits with an error; report that as a cancellation
    let frames = match extract_frames(&ffmpeg, &cli.source, &opts) {
        Ok(frames) => frames,
        Err(_) if cancel.load(Ordering::Relaxed) => bail!("cancelled during frame extraction"),
        Err(e) => return Err(e),
    };
    println!("Extracted {} frames", frames.paths().len());

    let mut report = |done: usize, total: usize| eprint!("\rBuilding PDF: {done}/{total}");
    let outcome = build_pdf(&frames, &out_file, Some(&cancel), Some(&mut report))?;
    eprintln!();

    frames.close()?;
    match outcome {
        Outcome::Written => println!("Wrote '{}'", out_file.display()),
        Outcome::Cancelled => bail!("cancelled during PDF generation"),
    }

    Ok(())
}
