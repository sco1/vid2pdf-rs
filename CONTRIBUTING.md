# Contributing

## AI Contributions
AI contributions are not unwelcome, but contributors MUST disclose when AI tools have materially contributed to the submitted content. Contributors take ownership of, and are expected to fully review and understand all AI output. Low-effort submissions that appear to be unreviewed AI output may be rejected without feedback.

## Rust Version Support
The minimum supported Rust version (MSRV) is set by `rust-version` in the workspace [`Cargo.toml`](./Cargo.toml), and CI tests against both the MSRV and the latest stable toolchain.

## Development Environment
Development is done with the latest stable Rust toolchain, installed via [rustup](https://rustup.rs/).

This is a Cargo workspace with three crates:

  * `crates/vid2pdf-core`: Frame extraction & PDF assembly library
  * `crates/vid2pdf-cli`: The `vid2pdf` command-line interface
  * `crates/vid2pdf-gui`: The `vid2pdf-gui` desktop application

[ffmpeg](https://www.ffmpeg.org/download.html) is needed to run either application locally.

### Formatting
The formatting configuration in [`.rustfmt.toml`](./.rustfmt.toml) uses unstable options, so formatting requires a nightly `rustfmt`:

```bash
$ rustup toolchain install nightly --profile minimal --component rustfmt
$ cargo +nightly fmt
```

### Linting
Clippy warnings are treated as errors in CI:

```bash
$ cargo clippy --all-targets --locked -- -D warnings
```

### Documentation
All public items must be formally documented, and documentation for non-trivial private items is highly encouraged.

Rustdoc warnings for `vid2pdf-core` are treated as errors in CI:

```bash
$ RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --package vid2pdf-core
```

## Testing
Tests are run with `cargo test`:

```bash
$ cargo test --locked
```

New functionality is expected to come with tests where feasible.

The test suite intentionally does not invoke ffmpeg. Code paths that depend on ffmpeg's behavior must be verified locally against a real ffmpeg install; unit tests against mock outputs, where feasible, are encouraged.

### README Content
The CLI help text in the [README](./README.md) and the [PyPI README](./PYPI_README.md) is generated with [cog](https://cog.readthedocs.io/en/latest/) from the CLI's `--help` output. If you change the CLI's arguments or help text, regenerate it:

```bash
$ pip install cogapp
$ cog -r README.md PYPI_README.md
```

### Development Helpers
Repository maintenance scripts live in the `build_utils` Python package and require Python 3.11+. Install the development dependencies from the `dev` group in [`pyproject.toml`](./pyproject.toml):

```bash
$ python -m pip install --group dev
```

Or, with [uv](https://docs.astral.sh/uv/), which installs the `dev` group by default:

```bash
$ uv sync
```

The helpers are run as a module from the repository root:

```bash
$ python -m build_utils --help
```

  * `icons`: Regenerate the derived application icons (`.ico`, `.icns`, and the 256px window icon) from `assets/icon/app_icon.png`, which must be a square PNG of at least 1024x1024 pixels
  * `dummy-video OUT`: Render a synthetic test clip to `OUT`; requires ffmpeg with libx264 on `PATH`
  * `join-screenshots LIGHT DARK OUT`: Join same-size light and dark theme screenshots along the diagonal, as used for the GUI screenshot in the README

Python code is formatted and linted with [ruff](https://docs.astral.sh/ruff/) and [isort](https://pycqa.github.io/isort/), and type checked with [ty](https://docs.astral.sh/ty/):

```bash
$ ruff format build_utils
$ isort build_utils
$ ruff check build_utils
$ ty check build_utils
```
