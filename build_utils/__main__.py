"""Command-line entry point for the development helpers.

Usage, from the repository root:

    python -m pip install --group dev
    python -m build_utils --help
"""

import argparse
from pathlib import Path

from build_utils import join_screenshots, make_dummy_video, make_icons


def run_icons(args: argparse.Namespace) -> int:
    make_icons.main()
    return 0


def run_dummy_video(args: argparse.Namespace) -> int:
    return make_dummy_video.main(args.out)


def run_join_screenshots(args: argparse.Namespace) -> int:
    join_screenshots.main(args.light, args.dark, args.out)
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="python -m build_utils", description="vid2pdf-rs development helpers."
    )
    commands = parser.add_subparsers(title="commands", required=True, metavar="COMMAND")

    icons = commands.add_parser(
        "icons",
        help="Regenerate the derived application icons from assets/icon/app_icon.png.",
    )
    icons.set_defaults(func=run_icons)

    dummy_video = commands.add_parser(
        "dummy-video",
        help="Render a synthetic test clip; requires ffmpeg with libx264 on PATH.",
    )
    dummy_video.add_argument("out", type=Path, help="Output video path, e.g. dummy.mp4")
    dummy_video.set_defaults(func=run_dummy_video)

    join = commands.add_parser(
        "join-screenshots",
        help="Join same-size light and dark screenshots along the diagonal.",
    )
    join.add_argument("light", type=Path, help="Light theme screenshot")
    join.add_argument("dark", type=Path, help="Dark theme screenshot")
    join.add_argument("out", type=Path, help="Output image path")
    join.set_defaults(func=run_join_screenshots)

    return parser


def main() -> int:
    args = build_parser().parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
