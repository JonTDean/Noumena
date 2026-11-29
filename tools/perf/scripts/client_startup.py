#!/usr/bin/env python3
"""Measure a fresh client process through its normal-menu GPU capture and shutdown.

This upper bound includes dynamic linking, PNG encoding and process shutdown.
It does not flush the operating system's disk cache. Inspect the PNG to verify
that the normal menu is visible; timing alone cannot prove its contents.
"""
import argparse
import json
import os
from pathlib import Path
import struct
import shutil
import tempfile
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--binary", required=True, type=Path)
parser.add_argument("--screenshot", required=True, type=Path)
parser.add_argument("--out", required=True, type=Path)
parser.add_argument("--library-dir", action="append", default=[])
args = parser.parse_args()
if args.screenshot.exists() or args.out.exists():
    parser.error("choose new screenshot and result paths")
if args.screenshot.resolve() == args.out.resolve():
    parser.error("screenshot and result paths must differ")
child_env = os.environ.copy()
if args.library_dir:
    child_env["LD_LIBRARY_PATH"] = os.pathsep.join(args.library_dir)
# Exclusive reservations reject existing files and dangling symlinks, even across runs.
# The child writes only a private capture; publication uses our reserved file descriptors.
# A failed run can leave empty reservations, never a successful result metric.
with tempfile.TemporaryDirectory(prefix="noumena-startup-") as scratch:
    capture = Path(scratch) / "capture.png"
    with args.screenshot.open("xb") as screenshot_output, args.out.open("x", encoding="utf-8") as result_output:
        started = time.perf_counter()
        subprocess.run(
            [str(args.binary.resolve()), str(capture)],
            env=child_env,
            check=True,
            timeout=30,
        )
        elapsed_ms = (time.perf_counter() - started) * 1000
        with capture.open("rb") as captured:
            header = captured.read(24)
        if len(header) != 24 or header[:8] != b"\x89PNG\r\n\x1a\n" or header[12:16] != b"IHDR":
            raise RuntimeError("the client did not produce a PNG capture")
        width, height = struct.unpack(">II", header[16:24])
        if width == 0 or height == 0:
            raise RuntimeError("the client capture is empty")
        result = {
            "scenario": "client-startup",
            "ticks": 0,
            "ticks_per_second": 0.0,
            "elapsed_ms": elapsed_ms,
            "details": {
                "width_px": width,
                "height_px": height,
                "includes_capture_and_shutdown": 1,
            },
        }
        with capture.open("rb") as captured:
            shutil.copyfileobj(captured, screenshot_output)
        screenshot_output.close()
        result_output.write(json.dumps([result], indent=2) + "\n")
print(f"client-startup upper bound: {elapsed_ms:.1f} ms")
