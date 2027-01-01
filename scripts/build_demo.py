#!/usr/bin/env python3
"""Put the WebAssembly stemmer into the demo page, so the page works as one file.

    wasm-pack build wasm --target web --profile wasm-release
    python3 scripts/build_demo.py

This fills the two generated parts of docs/demo/index.html: the JavaScript glue that wasm-bindgen
wrote, and the .wasm file as base64 text. The rest of the page is edited by hand.
"""

import argparse
import base64
import datetime
import gzip
import re
import subprocess
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Changes here alter what the stemmer answers, so the page must say when they are uncommitted.
ENGINE_PATHS = ["crates", "wasm/src", "wasm/Cargo.toml", "Cargo.toml", "Cargo.lock"]

GLUE = re.compile(
    r"(// BEGIN generated wasm-bindgen glue\n).*?(// END generated wasm-bindgen glue\n)", re.S
)
BYTES = re.compile(
    r"(<!-- BEGIN generated wasm bytes -->\n).*?(<!-- END generated wasm bytes -->\n)", re.S
)


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout.strip()


def build_label() -> str:
    try:
        commit = git("rev-parse", "--short", "HEAD")
        if git("status", "--porcelain", "--", *ENGINE_PATHS):
            commit += " with uncommitted changes"
        return commit
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def replace_once(pattern: re.Pattern, page: str, body: str, what: str) -> str:
    page, count = pattern.subn(lambda m: m.group(1) + body + m.group(2), page)
    if count != 1:
        sys.exit(f"ERROR: expected one {what} block in the page, found {count}")
    return page


def size(n: int) -> str:
    return f"{n:,} bytes ({n / 1024:.1f} KiB)"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--pkg", default=str(ROOT / "wasm/pkg"), help="wasm-pack output folder")
    parser.add_argument("--page", default=str(ROOT / "docs/demo/index.html"))
    parser.add_argument("--out", help="Where to write the page (default: overwrite --page)")
    args = parser.parse_args()

    pkg = Path(args.pkg)
    glue = (pkg / "oz_wasm.js").read_text(encoding="utf-8")
    wasm = (pkg / "oz_wasm_bg.wasm").read_bytes()

    # The page calls the glue's own start function; stop here if wasm-bindgen renames it.
    if "__wbg_init as default" not in glue:
        sys.exit("ERROR: the glue no longer exports __wbg_init; update docs/demo/index.html")
    if "</script" in glue.lower():
        sys.exit("ERROR: the glue contains </script and cannot be put inside the page")

    encoded = "\n".join(textwrap.wrap(base64.b64encode(wasm).decode("ascii"), 100))
    built = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    bytes_block = (
        f'<script id="oz-wasm" type="application/octet-stream" '
        f'data-commit="{build_label()}" data-built="{built}">\n{encoded}\n</script>\n'
    )

    page = Path(args.page).read_text(encoding="utf-8")
    page = replace_once(GLUE, page, glue.rstrip("\n") + "\n", "glue")
    page = replace_once(BYTES, page, bytes_block, "wasm bytes")

    out = Path(args.out or args.page)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(page, encoding="utf-8", newline="\n")

    data = page.encode("utf-8")
    print(f"wasm: {size(len(wasm))}, gzip -9: {size(len(gzip.compress(wasm, 9)))}")
    print(f"page: {size(len(data))}, gzip -9: {size(len(gzip.compress(data, 9)))}")
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
