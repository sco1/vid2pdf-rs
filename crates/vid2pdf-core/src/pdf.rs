use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use krilla::{
    Document,
    geom::{Size, Transform},
    image::Image,
    page::PageSettings,
};

use crate::{
    error::{Error, Result},
    ffmpeg::{FrameFormat, Frames},
};

/// Request smoothing from PDF viewers when frames are drawn at a scale other than 1:1.
const INTERPOLATE: bool = true;

/// PDF points per millimeter (72 points per inch, 25.4 millimeters per inch).
const PT_PER_MM: f32 = 72.0 / 25.4;

/// Width of an A4 landscape page, in points.
const A4_LANDSCAPE_WIDTH: f32 = 297.0 * PT_PER_MM;

/// Height of an A4 landscape page, in points.
const A4_LANDSCAPE_HEIGHT: f32 = 210.0 * PT_PER_MM;

/// Position and size of a frame drawn on a page, in points.
///
/// Coordinates are measured from the page's top-left corner, with y increasing downward.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placement {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// Scale an image to fit within the page, preserving its aspect ratio, and center it.
///
/// The image is scaled by whichever dimension is more constrained, so it touches two opposing page
/// edges and leaves equal margins along the other axis. Images smaller than the page are scaled up.
///
/// Image dimensions are expected to be non-zero.
fn fit_to_page(image_w: u32, image_h: u32, page_w: f32, page_h: f32) -> Placement {
    let (image_w, image_h) = (image_w as f32, image_h as f32);
    let scale = (page_w / image_w).min(page_h / image_h);

    let width = image_w * scale;
    let height = image_h * scale;

    Placement {
        x: (page_w - width) / 2.0,
        y: (page_h - height) / 2.0,
        width,
        height,
    }
}

/// Read a frame from disk and prepare it for embedding.
///
/// JPEG frames are embedded as-is; PNG frames are decoded and recompressed losslessly.
fn load_frame(path: &Path, format: FrameFormat) -> Result<Image> {
    let bytes = fs::read(path).map_err(|source| Error::FrameRead {
        path: path.to_path_buf(),
        source,
    })?;
    let image = match format {
        FrameFormat::Jpeg => Image::from_jpeg(bytes.into(), INTERPOLATE),
        FrameFormat::Png => Image::from_png(bytes.into(), INTERPOLATE),
    };
    image.map_err(|reason| Error::FrameDecode {
        path: path.to_path_buf(),
        reason,
    })
}

/// Result of a PDF build that did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The PDF was written to the output file.
    Written,
    /// The build was cancelled; no file was written.
    Cancelled,
}

/// Join extracted frames into a PDF, one frame centered on each A4 landscape page.
///
/// Each frame is scaled to fit its page while preserving its aspect ratio, leaving equal margins
/// along the axis it does not fill. The PDF is assembled in memory and written to `out_file` in a
/// single write once complete, replacing any existing file.
///
/// If `cancel` is provided, it is checked before each frame is added and again before the file is
/// written; once it is set, the build stops and returns [`Outcome::Cancelled`] without writing
/// anything.
///
/// If `on_progress` is provided, it is called after each page is added with the number of pages
/// completed and the total number of frames. Serializing the finished PDF happens after the final
/// progress call.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{
///     Extraction, ExtractOptions, FrameFormat, Outcome, build_pdf, extract_frames, resolve_ffmpeg,
/// };
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// let opts = ExtractOptions { start: None, end: None, format: FrameFormat::Jpeg };
/// let Extraction::Complete(frames) =
///     extract_frames(&ffmpeg, Path::new("clip.mp4"), &opts, None, None)?
/// else {
///     unreachable!("extraction is only cancelled through the cancel flag");
/// };
///
/// let mut report = |done: usize, total: usize| println!("{done}/{total}");
/// let outcome = build_pdf(&frames, Path::new("clip.pdf"), None, Some(&mut report))?;
/// assert_eq!(outcome, Outcome::Written);
/// frames.close()?;
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
///
/// # Errors
/// Returns an error if a frame cannot be read or decoded, if the PDF cannot be serialized, or if
/// `out_file` cannot be written.
pub fn build_pdf(
    frames: &Frames,
    out_file: &Path,
    cancel: Option<&AtomicBool>,
    mut on_progress: Option<&mut dyn FnMut(usize, usize)>,
) -> Result<Outcome> {
    let is_cancelled = || cancel.is_some_and(|c| c.load(Ordering::Relaxed));
    let total_frames = frames.paths().len();
    let mut out_pdf = Document::new();

    for (idx, img_path) in frames.paths().iter().enumerate() {
        if is_cancelled() {
            return Ok(Outcome::Cancelled);
        }

        let image = load_frame(img_path, frames.format())?;
        let (image_w, image_h) = image.size();
        let placement = fit_to_page(image_w, image_h, A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT);

        let page_settings = PageSettings::from_wh(A4_LANDSCAPE_WIDTH, A4_LANDSCAPE_HEIGHT)
            .expect("A4 page dimensions are positive constants");
        let draw_size =
            Size::from_wh(placement.width, placement.height).ok_or_else(|| Error::FrameDecode {
                path: img_path.clone(),
                reason: format!("invalid image size {image_w}x{image_h}"),
            })?;

        let mut page = out_pdf.start_page_with(page_settings);
        let mut surface = page.surface();
        surface.push_transform(&Transform::from_translate(placement.x, placement.y));
        surface.draw_image(image, draw_size);
        surface.pop(); // Every push must be popped before the surface is dropped, or krilla panics
        surface.finish();
        page.finish();

        if let Some(report) = on_progress.as_mut() {
            report(idx + 1, total_frames);
        }
    }

    let bytes = out_pdf
        .finish()
        .map_err(|e| Error::PdfSerialize(Box::new(e)))?;
    if is_cancelled() {
        return Ok(Outcome::Cancelled);
    }

    fs::write(out_file, bytes).map_err(|source| Error::PdfWrite {
        path: out_file.to_path_buf(),
        source,
    })?;
    Ok(Outcome::Written)
}

/// Build the default PDF path for a source video: `<dir>/<source stem>.pdf`.
///
/// `dir` is `out_dir` if provided, otherwise the directory containing `source`. Only the final
/// extension is replaced, so `my.talk.mp4` becomes `my.talk.pdf`. The filesystem is not accessed;
/// callers are responsible for checking that the directory exists.
///
/// # Examples
/// ```
/// use std::path::Path;
///
/// use vid2pdf_core::output_path;
///
/// let source = Path::new("videos/clip.mp4");
/// assert_eq!(output_path(source, None)?, Path::new("videos/clip.pdf"));
/// assert_eq!(output_path(source, Some(Path::new("out")))?, Path::new("out/clip.pdf"));
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
///
/// # Errors
/// Returns an error if `source` has no file name to derive the PDF name from, e.g. `..`.
pub fn output_path(source: &Path, out_dir: Option<&Path>) -> Result<PathBuf> {
    let stem = source
        .file_stem()
        .ok_or_else(|| Error::NoFileName(source.to_path_buf()))?;
    let dir = out_dir.or_else(|| source.parent()).unwrap_or(Path::new(""));

    // Append rather than use `with_extension`, which would replace the last dot-segment of the stem
    let mut file_name = stem.to_os_string();
    file_name.push(".pdf");
    Ok(dir.join(file_name))
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;
