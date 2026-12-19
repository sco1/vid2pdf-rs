<p align="center" width="100%">
<picture>
  <img width="200" src="assets/icon/app_icon.png" alt="vid2pdf logo">
</picture>
</p>
<h1 align="center"> vid2pdf-rs </h1>

<p align="center">
<a href="https://github.com/sco1/vid2pdf-rs/releases"><img alt="GitHub Release" src="https://img.shields.io/github/v/release/sco1/vid2pdf-rs"></a>
<a href="https://pypi.org/project/vid2pdf/"><img alt="PyPI - Version" src="https://img.shields.io/pypi/v/vid2pdf"></a>
<a href="https://github.com/sco1/vid2pdf-rs/blob/main/LICENSE"><img alt="GitHub License" src="https://img.shields.io/github/license/sco1/vid2pdf-rs?color=magenta"></a>
</p>

Helper utility for converting a video file into a PDF image series.

Inspired by my `vid2pdf` [Python](https://github.com/sco1/vid2pdf) CLI and [Flutter](https://github.com/sco1/vid2pdf-flutter/) GUI implementations.

## Installation
### External Dependencies
#### ffmpeg
`vid2pdf` requires ffmpeg to be available on the host system. The latest version of ffmpeg can be downloaded from [ffmpeg.org](https://www.ffmpeg.org/download.html). If present, ffprobe is used to assist with guarding against potentially large extraction requests; this is typically distributed alongside ffmpeg in its release distribution and should not have to be downloaded separately.

### Prebuilt Binaries
OS-specific binaries for all supported platforms are [built in CI](https://github.com/sco1/vid2pdf-rs/blob/main/.github/workflows/release.yml) for every tagged release. The latest release may be found [here](https://github.com/sco1/vid2pdf-rs/releases/latest).

#### macOS Gatekeeper
The `vid2pdf` macOS builds are not signed with an Apple Developer ID or notarized, so Gatekeeper blocks them the first time they are opened after being downloaded with a web browser. See: ["Safely open apps on your Mac"](https://support.apple.com/en-us/102445) for options to allow their use.

Installations from PyPI, or from source using `cargo install`, are not affected.

### Installing From Source
`vid2pdf` requires a Rust 1.95+ toolchain with Cargo.

### PyPI
The `vid2pdf` CLI is available on [PyPI](https://pypi.org/project/vid2pdf/) as a native executable.

#### CLI
Install a tagged release from the GitHub repository:

```shell
cargo install --locked --git https://github.com/sco1/vid2pdf-rs --tag v2.0.0 vid2pdf-cli
```

You can confirm proper installation via the `vid2pdf` CLI:

<!-- [[[cog
import subprocess

help_text = subprocess.run(
    ["cargo", "run", "--quiet", "--locked", "--bin", "vid2pdf", "--", "--help"],
    check=True,
    capture_output=True,
    text=True,
).stdout

cog.outl("```text")
cog.outl("$ vid2pdf --help")
cog.out(help_text)
cog.outl("```")
]]] -->
```text
$ vid2pdf --help
Command-line tool to convert a video file to a PDF image series.

Usage: vid2pdf [OPTIONS] <SOURCE>

Arguments:
  <SOURCE>  Source video

Options:
  -o, --out-dir <DIRECTORY>      Override destination directory
  -s, --start <START>            Start time, as [HH:]MM:SS[.m...] or S+[.m...] (omit for video start)
  -e, --end <END>                End time, as [HH:]MM:SS[.m...] or S+[.m...] (omit for video end)
  -f, --frame-type <FRAME_TYPE>  Intermediate frame format [default: jpeg] [possible values: png, jpeg]
      --ffmpeg-path <PATH>       ffmpeg location: the executable, its directory, or ffmpeg's base directory
  -y, --yes                      Skip the confirmation prompt for long clips
  -h, --help                     Print help
  -V, --version                  Print version
```
<!-- [[[end]]] (sum: RnlyZFDTSa) -->

#### GUI
Install a tagged release from the GitHub repository:

```shell
cargo install --locked --git https://github.com/sco1/vid2pdf-rs --tag v2.0.0 vid2pdf-gui
```

<p align="center" width="100%">
<picture>
  <img width="60%" src="doc/gui_screenshot_split.png" alt="vid2pdf GUI">
</picture>
</p>

## Usage
For example:

```shell
vid2pdf myvideo.mp4 -s 1:00 -e 2:30 -o out
```

### ffmpeg Path
By default, `vid2pdf` assumes that ffmpeg is available in your system `PATH`. If this isn't an option, or you want to specify an alternate location, you can do so using the `FFMPEG_PATH` environment variable.

Resolution of the ffmpeg binary is accomplished according to the following precedence:

  1. The `--ffmpeg-path` option (CLI) or the ffmpeg location setting (GUI)
  2. `FFMPEG_PATH` environment variable, if set
  3. `ffmpeg` on the system `PATH`

### Timestamp Specification
Start & end timestamps can be specified based on ffmpeg's [time duration specification syntax](https://www.ffmpeg.org/ffmpeg-utils.html#time-duration-syntax):

- `[HH:]MM:SS[.m...]`
- `S+[.m...]`

For example, to specify `1` minute & `5.5` seconds, you can use `01:05.5` or `65.5`.

To use the video's start and/or end times, their respective options can be omitted.

**NOTE:** Time specifications are passed straight through to ffmpeg, so any format understood by ffmpeg may be used. However, the large request guard only understands the two forms specified above and will be skipped if it receives a specification string it cannot understand.

### Frame Type
By default, frames are extracted to JPEG; while a high quality setting is utilized, this is still a lossy format and may generate compression artifacts in the compiled PDF. PNG frames are available as an alternative option, which retains the original video quality at the cost of increased size and processing time.

### PDF Output Location
The generated PDF is built as `<video name>.pdf`, located alongside the source video by default; `--out-dir` may be used to specify an existing folder as the target.

**NOTE:** Any existing PDF of the same name will be overwritten and cannot be recovered.

## Third-Party Assets
The GUI uses the [Monaspace](https://github.com/githubnext/monaspace) Neon font, Copyright (c) 2023 GitHub, licensed under the [SIL Open Font License 1.1](assets/fonts/OFL.txt).
