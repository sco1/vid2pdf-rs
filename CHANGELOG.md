# Changelog

Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`<major>`.`<minor>`.`<patch>`)

## `v1.1.0`

### Added
* GUI: Add a video preview panel beside the conversion form, allowing the user to visually select the start and end times
* Core: Add a `grab_frame` helper to extract a single frame from the provided video timestamp
* Core: Add a `format_timestamp` helper to format seconds as a timestamp that `parse_timestamp` accepts

### Changed
* Core: Probing now attempts to determine the length of the source video file from the length of its first video stream, then a DURATION tag, if set, falling back to the overall container length
* GUI: The window opens at its default size on each launch; the window size and the layout of its panels are no longer persisted between launches
* GUI: The conversion form now scrolls when the window is too short

## `v1.0.0`

Initial release 🎉
