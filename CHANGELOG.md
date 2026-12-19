# Changelog

Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`<major>`.`<minor>`.`<patch>`)

## `v2.0.0`

This is a housekeeping release to transition PyPI publishing of vid2pdf to the Rust CLI implementation.

## `v1.1.0`

### Added
* Core: Add a `grab_frame` helper to extract a single frame from the provided video timestamp
* Core: Add a `format_timestamp` helper to format seconds as a timestamp that `parse_timestamp` accepts
* Core: Add a `format_duration` helper to format seconds as a duration rounded to the whole second, e.g. `1:05` or `1:00:05`
* Core: Add an `Error::ffmpeg_stderr` method to retrieve ffmpeg's error output, if any, from a failed extraction or frame grab
* GUI: Add a video preview panel beside the conversion form, allowing the user to visually select the start and end times

### Changed
* Core: Probing now attempts to determine the length of the source video file from the length of its first video stream, then a DURATION tag, if set, falling back to the overall container length
* Core: The `Error::FfmpegFailed` message no longer includes ffmpeg's error output; use `Error::ffmpeg_stderr` to retrieve it
* Core: `RequestSize::needs_confirmation` now compares the rounded frame estimate against `MAX_FRAMES`, matching the frame count shown in its `Display` output
* CLI: When ffmpeg exits with an error, its output is shown after the error message under an `ffmpeg output:` heading
* GUI: The window opens at its default size on each launch; the window size and the layout of its panels are no longer persisted between launches
* GUI: The conversion form now scrolls when the window is too short
* GUI: Preview error messages now include their underlying causes

## `v1.0.0`

Initial release 🎉
