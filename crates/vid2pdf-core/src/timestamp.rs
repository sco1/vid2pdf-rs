/// Parse a timestamp into seconds, accepting a subset of ffmpeg's time duration syntax.
///
/// Two forms are supported:
///   * `[HH:]MM:SS[.m...]`, where minutes and seconds must be below 60 and hours are unbounded
///   * `S+[.m...]`, a plain number of seconds
///
/// Returns `None` for anything else, including ffmpeg forms outside this subset such as negative
/// values or unit suffixes (`500ms`). Surrounding whitespace is ignored.
///
/// [`ExtractOptions`](crate::ExtractOptions) passes its times to ffmpeg as written, so a time this
/// rejects may still be accepted by ffmpeg; use this to restrict input to the forms that
/// [`estimate_request`](crate::estimate_request) can size.
///
/// # Examples
/// ```
/// use vid2pdf_core::parse_timestamp;
///
/// assert_eq!(parse_timestamp("1:05.5"), Some(65.5));
/// assert_eq!(parse_timestamp("01:00:05"), Some(3605.0));
/// assert_eq!(parse_timestamp("65.5"), Some(65.5));
///
/// assert_eq!(parse_timestamp("1:75"), None);
/// assert_eq!(parse_timestamp("500ms"), None);
/// ```
pub fn parse_timestamp(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().split(':').collect();

    match parts.as_slice() {
        [seconds] => parse_decimal(seconds),
        [minutes, seconds] => {
            let minutes = parse_sexagesimal(minutes)?;
            Some(minutes * 60.0 + parse_clock_seconds(seconds)?)
        }
        [hours, minutes, seconds] => {
            let hours = parse_whole(hours)?;
            let minutes = parse_sexagesimal(minutes)?;
            Some(hours * 3600.0 + minutes * 60.0 + parse_clock_seconds(seconds)?)
        }
        _ => None,
    }
}

/// Format seconds as a timestamp that [`parse_timestamp`] accepts: `M:SS.mmm`, or `H:MM:SS.mmm`
/// from one hour.
///
/// The time is rounded down to the millisecond, so the timestamp of a frame is never later than the
/// frame itself; seeking to it then lands on that frame rather than the next. Negative and
/// non-finite values format as zero.
///
/// # Examples
/// ```
/// use vid2pdf_core::{format_timestamp, parse_timestamp};
///
/// assert_eq!(format_timestamp(65.5), "1:05.500");
/// assert_eq!(format_timestamp(3605.0), "1:00:05.000");
/// assert_eq!(parse_timestamp(&format_timestamp(65.5)), Some(65.5));
/// ```
pub fn format_timestamp(seconds: f64) -> String {
    // The small offset absorbs floating point error, e.g. 2.0 computed as 1.9999999999999998
    let millis = if seconds.is_finite() && seconds > 0.0 {
        (seconds * 1000.0 + 1e-6).floor() as u64
    } else {
        0
    };

    let (hours, minutes) = (millis / 3_600_000, (millis / 60_000) % 60);
    let (seconds, millis) = ((millis / 1000) % 60, millis % 1000);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}.{millis:03}")
    } else {
        format!("{minutes}:{seconds:02}.{millis:03}")
    }
}

/// Format a human readable time duration as `M:SS` or `H:MM:SS`.
///
/// The provided duration is rounded to the nearest second. Use [`format_timestamp`] for a time to
/// pass back to ffmpeg or to [`parse_timestamp`], as it keeps milliseconds.
///
/// Negative and NaN values format as `0:00`.
///
/// # Examples
/// ```
/// use vid2pdf_core::format_duration;
///
/// assert_eq!(format_duration(65.4), "1:05");
/// assert_eq!(format_duration(3605.0), "1:00:05");
/// ```
pub fn format_duration(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let (hours, minutes, seconds) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Parse a non-empty run of ASCII digits.
fn parse_whole(text: &str) -> Option<f64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Parse a whole-number minutes or seconds component, which must be below 60.
fn parse_sexagesimal(text: &str) -> Option<f64> {
    parse_whole(text).filter(|&value| value < 60.0)
}

/// Parse the seconds component of a clock timestamp, which may be fractional but must be below 60.
fn parse_clock_seconds(text: &str) -> Option<f64> {
    parse_decimal(text).filter(|&value| value < 60.0)
}

/// Parse digits with an optional fractional part, e.g. `90` or `90.25`.
///
/// Validated by hand because `f64::from_str` also accepts forms ffmpeg does not, such as `1e3`,
/// `+5` or `inf`.
fn parse_decimal(text: &str) -> Option<f64> {
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text, None),
    };

    parse_whole(whole)?;
    if let Some(fraction) = fraction {
        parse_whole(fraction)?;
    }
    text.parse().ok()
}

#[cfg(test)]
#[path = "timestamp_tests.rs"]
mod tests;
