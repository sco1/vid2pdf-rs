/// Parse an ffmpeg-style timestamp into seconds.
///
/// Supports the two forms documented by the CLI:
///   * `[HH:]MM:SS[.m...]`, where minutes and seconds must be below 60 and hours are unbounded
///   * `S+[.m...]`, a plain number of seconds
///
/// Returns `None` for anything else, including ffmpeg forms outside this subset such as negative
/// values or unit suffixes (`500ms`). Surrounding whitespace is ignored.
pub(crate) fn parse_timestamp(text: &str) -> Option<f64> {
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
