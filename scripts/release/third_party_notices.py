#!/usr/bin/env python3
"""Write docs/THIRD-PARTY-NOTICES.txt: the licences of the code from other projects that is
compiled into the ready-built packages (the oz command, the WebAssembly file, the Python
wheels and the Node.js modules).

The list comes from the Cargo.lock files, so it changes when a dependency changes. The release
workflow runs this with --check and stops if the committed file is out of date.

    python3 scripts/release/third_party_notices.py          # write the file
    python3 scripts/release/third_party_notices.py --check  # fail if it is out of date

A crate that may be used under Apache-2.0 is covered by the LICENSE file of this project, which
is that licence; it is listed with its name only. A crate that may be used under Unlicense,
CC0-1.0 or 0BSD needs no notice; it is listed too. For every other crate the file holds the
full text of its licence files. It also holds musl's licence, because the Linux builds of the
oz command link musl in.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "THIRD-PARTY-NOTICES.txt"
LICENCES = ROOT / "scripts" / "release" / "licenses"

# (what it is, the Cargo workspace, the crates that are built into it)
BUILDS = [
    ("oz command", "Cargo.toml", ["oz-cli"]),
    ("WebAssembly", "Cargo.toml", ["oz-wasm"]),
    ("Python", "bindings/python/Cargo.toml", ["oz-stemmer-py"]),
    ("Node.js", "bindings/node/Cargo.toml", ["oz-stemmer-node"]),
]

# Licences that need no text here: Apache-2.0 is this project's own LICENSE file.
COVERED = {"Apache-2.0"}
NO_NOTICE = {"Unlicense", "CC0-1.0", "0BSD"}

# Crates whose package has no licence file: the text from their repository.
FALLBACK = {
    "napi": "napi-rs-MIT.txt",
    "napi-sys": "napi-rs-MIT.txt",
}

LICENCE_FILE = re.compile(r"^(licen[cs]e|copying|copyright|notice)([-_.].*)?$", re.IGNORECASE)


def needs_text(expression: str) -> bool:
    """True unless every AND part of the SPDX expression allows a licence in COVERED or NO_NOTICE."""
    expression = expression.replace("/", " OR ")
    for part in re.split(r"\s+AND\s+", expression):
        choices = {c.strip("() ") for c in re.split(r"\s+OR\s+", part)}
        if not choices & (COVERED | NO_NOTICE):
            return True
    return False


def licence_texts(package: dict) -> list[tuple[str, str]]:
    folder = Path(package["manifest_path"]).parent
    files = []
    for path in sorted(folder.iterdir()):
        if not path.is_file() or not LICENCE_FILE.match(path.name):
            continue
        name = path.name.lower()
        # The Apache-2.0 text is this project's LICENSE; COPYING in fst and memchr only points
        # to the other files.
        if "apache" in name or name == "copying":
            continue
        files.append((path.name, path.read_text(encoding="utf-8").strip()))
    return files


def notice_files(package: dict) -> list[tuple[str, str]]:
    folder = Path(package["manifest_path"]).parent
    return [
        (p.name, p.read_text(encoding="utf-8").strip())
        for p in sorted(folder.iterdir())
        if p.is_file() and p.name.lower().startswith("notice")
    ]


_METADATA: dict[str, dict] = {}


def metadata(manifest: str) -> dict:
    if manifest not in _METADATA:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path",
             str(ROOT / manifest)],
            check=True, capture_output=True, text=True,
        ).stdout
        _METADATA[manifest] = json.loads(out)
    return _METADATA[manifest]


def crates_in(manifest: str, roots: list[str]) -> dict[str, dict]:
    """The registry crates linked into `roots`: normal dependencies, without proc macros."""
    meta = metadata(manifest)
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    start = [p["id"] for p in meta["packages"] if p["name"] in roots and p["source"] is None]
    if len(start) != len(roots):
        sys.exit(f"error: {manifest} does not have all of {roots}")
    seen: set[str] = set()
    todo = list(start)
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if not any(k["kind"] is None for k in dep["dep_kinds"]):
                continue  # only a build or dev dependency
            target_kinds = {k for t in packages[dep["pkg"]]["targets"] for k in t["kind"]}
            if "proc-macro" in target_kinds:
                continue  # runs in the compiler, is not in the program
            todo.append(dep["pkg"])
    return {
        f'{packages[p]["name"]} {packages[p]["version"]}': packages[p]
        for p in seen
        if packages[p]["source"] is not None
    }


def render() -> str:
    used: dict[str, dict] = {}
    where: dict[str, list[str]] = {}
    for label, manifest, roots in BUILDS:
        for key, package in crates_in(manifest, roots).items():
            used[key] = package
            where.setdefault(key, []).append(label)

    lines = [
        "Third-party notices for the ready-built packages of Öz",
        "=======================================================",
        "",
        "The oz command, the WebAssembly package, the Python wheels and the Node.js modules",
        "contain code from the projects below. This file is made by",
        "scripts/release/third_party_notices.py from the Cargo.lock files.",
        "",
        "Öz itself is under the Apache License 2.0 (the LICENSE file); its word list keeps the",
        "licences of its sources (the NOTICE and LICENSE-TRmorph files).",
        "",
        "The Rust standard library (MIT OR Apache-2.0) is in every package. It, and every crate",
        "below whose licence allows Apache-2.0, is used under Apache-2.0, whose text is the",
        "LICENSE file. Crates under Unlicense, CC0-1.0 or 0BSD need no notice. The full licence",
        "text of every other crate follows the list.",
        "",
        "Each line gives the crate, its licence and the packages it is in: the oz command,",
        "WebAssembly (oz-stemmer-wasm), Python (oz-stemmer) and Node.js (oz-stemmer).",
        "",
        "Crates",
        "------",
        "",
    ]
    texts: list[str] = []
    for key in sorted(used):
        package = used[key]
        expression = package["license"] or "(no licence field)"
        lines.append(f"{key}  [{expression}]  {', '.join(where[key])}")
        parts = []
        if needs_text(expression):
            parts = licence_texts(package)
            if not parts and package["name"] in FALLBACK:
                name = FALLBACK[package["name"]]
                parts = [(f"{name} (from the crate's repository)",
                          (LICENCES / name).read_text(encoding="utf-8").strip())]
            if not parts:
                sys.exit(f"error: {key} ({expression}) has no licence file; add one to FALLBACK")
        else:
            parts = notice_files(package)
        for name, text in parts:
            texts += ["", "-" * 72, f"{key}: {name}", "-" * 72, "", text]

    lines += texts
    lines += [
        "",
        "-" * 72,
        "musl 1.2.5: COPYRIGHT",
        "-" * 72,
        "",
        "The Linux builds of the oz command (x86_64-unknown-linux-musl and",
        "aarch64-unknown-linux-musl) link in musl, the C library of Rust's musl targets.",
        "",
        (LICENCES / "musl-1.2.5-COPYRIGHT.txt").read_text(encoding="utf-8").strip(),
        "",
    ]
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail if the file is out of date")
    args = parser.parse_args()
    text = render()
    if args.check:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"error: {OUT.relative_to(ROOT)} is out of date; run "
                  "python3 scripts/release/third_party_notices.py", file=sys.stderr)
            return 1
        print(f"{OUT.relative_to(ROOT)} is up to date")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
