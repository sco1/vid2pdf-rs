use vid2pdf_core::parse_timestamp;

/// Shown when a time is not in a supported form.
const TIME_FORMAT_ERROR: &str = "Use [HH:]MM:SS[.m] or decimal seconds";

/// Explains the accepted time forms.
pub(super) const TIME_HELP: &str =
    "ffmpeg supports two types of syntax for expressing time duration:

* [HH:]MM:SS[.m...]
* S+[.m...]

For example, to specify 1 minute & 5.5 seconds, you can use 01:05.5 or 65.5";

/// The first problem with a pair of typed times, if any; blank times are valid.
pub(super) fn time_error(start: &str, end: &str) -> Option<&'static str> {
    let parse = |text: &str| match non_blank(text) {
        None => Ok(None),
        Some(text) => parse_timestamp(&text).map(Some).ok_or(TIME_FORMAT_ERROR),
    };

    match (parse(start), parse(end)) {
        (Err(error), _) | (_, Err(error)) => Some(error),
        (Ok(Some(start)), Ok(Some(end))) if end <= start => Some("End must be after Start"),
        _ => None,
    }
}

/// `text` trimmed, or `None` if it is blank.
pub(super) fn non_blank(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;
