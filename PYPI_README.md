<p align="center">
  <img width="200" src="https://raw.githubusercontent.com/sco1/vid2pdf-rs/main/assets/icon/app_icon.png" alt="vid2pdf logo">
</p>
<h1 align="center"> vid2pdf </h1>

<p align="center">
<a href="https://pypi.org/project/vid2pdf/"><img alt="PyPI - Version" src="https://img.shields.io/pypi/v/vid2pdf"></a>
<a href="https://github.com/sco1/vid2pdf-rs/blob/main/LICENSE"><img alt="GitHub License" src="https://img.shields.io/github/license/sco1/vid2pdf-rs?color=magenta"></a>
</p>

Helper utility for converting a video file into a PDF image series.

This package installs the `vid2pdf` command-line tool from [vid2pdf-rs](https://github.com/sco1/vid2pdf-rs) as a native executable; it has no Python API. A desktop GUI and standalone binaries are also available from the [GitHub repository](https://github.com/sco1/vid2pdf-rs/releases).

## Installation
### ffmpeg
`vid2pdf` requires ffmpeg to be available on the host system. The latest version of ffmpeg can be downloaded from [ffmpeg.org](https://www.ffmpeg.org/download.html). If present, ffprobe is used to assist with guarding against potentially large extraction requests; this is typically distributed alongside ffmpeg in its release distribution and should not have to be downloaded separately.

### vid2pdf
Install as a standalone tool with [uv](https://docs.astral.sh/uv/) or [pipx](https://pipx.pypa.io/):

```shell
uv tool install vid2pdf
pipx install vid2pdf
```

Or install into an existing environment with pip:

```shell
pip install vid2pdf
```

Prebuilt wheels are published for:

- Windows x86_64
- macOS Apple Silicon (arm64)
- Linux x86_64 (glibc 2.28+ or musl 1.2+)

On other platforms, pip builds from the source distribution, which requires a Rust 1.95+ toolchain with Cargo.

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

## Usage
For example:

```shell
vid2pdf myvideo.mp4 -s 1:00 -e 2:30 -o out
```

### ffmpeg Path
By default, `vid2pdf` assumes that ffmpeg is available in your system `PATH`. If this isn't an option, or you want to specify an alternate location, you can do so using the `--ffmpeg-path` option or the `FFMPEG_PATH` environment variable. Either may point to the ffmpeg executable, the directory containing it, or ffmpeg's base directory.

Resolution of the ffmpeg binary is accomplished according to the following precedence:

  1. The `--ffmpeg-path` option
  2. `FFMPEG_PATH` environment variable, if set
  3. `ffmpeg` on the system `PATH`

### Timestamp Specification
Start & end timestamps can be specified based on ffmpeg's [time duration specification syntax](https://www.ffmpeg.org/ffmpeg-utils.html#time-duration-syntax):

- `[HH:]MM:SS[.m...]`
- `S+[.m...]`

For example, to specify `1` minute & `5.5` seconds, you can use `01:05.5` or `65.5`.

To use the video's start and/or end times, their respective options can be omitted.

**NOTE:** Time specifications are passed straight through to ffmpeg, so any format understood by ffmpeg may be used. However, the large request guard only understands the two forms specified above and will be skipped if it receives a specification string it cannot understand.

### Large Request Guard
Before extracting, `vid2pdf` estimates the number of frames in the requested span and asks for confirmation if it is large. Pass `--yes` to skip the prompt; without an interactive terminal, the request fails unless `--yes` is given.

### Frame Type
By default, frames are extracted to JPEG; while a high quality setting is utilized, this is still a lossy format and may generate compression artifacts in the compiled PDF. PNG frames are available as an alternative option, which retains the original video quality at the cost of increased size and processing time.

### PDF Output Location
The generated PDF is built as `<video name>.pdf`, located alongside the source video by default; `--out-dir` may be used to specify an existing folder as the target.

**NOTE:** Any existing PDF of the same name will be overwritten and cannot be recovered.
