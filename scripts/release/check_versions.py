#!/usr/bin/env python3
"""Check that every package of the release has the same version, and print it.

Used by the release workflow. With --tag, also check that the git tag (for example v0.1.0)
names the same version, and that CHANGELOG.md has a section for it.

    python3 scripts/release/check_versions.py
    python3 scripts/release/check_versions.py --tag v0.1.0
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Crates that go to crates.io, in the order they must be published.
CRATES = ["crates/oz-dict", "crates/oz-core", "cli", "crates/oz-tantivy"]
# Crates that are built into the other packages but are not published on their own.
OTHER_CRATES = ["wasm", "bindings/node", "bindings/python"]


def toml(path: str) -> dict:
    return tomllib.loads((ROOT / path).read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--tag", help="git tag to compare with, such as v0.1.0")
    args = parser.parse_args()

    workspace = toml("Cargo.toml")["workspace"]
    version = workspace["package"]["version"]
    found: dict[str, str] = {"Cargo.toml [workspace.package]": version}
    errors: list[str] = []

    for name in ("oz-core", "oz-dict"):
        dep = workspace["dependencies"][name]
        found[f"Cargo.toml [workspace.dependencies] {name}"] = dep.get("version", "(none)")

    for folder in CRATES + OTHER_CRATES:
        package = toml(f"{folder}/Cargo.toml")["package"]
        v = package["version"]
        found[f"{folder}/Cargo.toml"] = version if v == {"workspace": True} else v
        if folder in CRATES and package.get("publish", True) is False:
            errors.append(f"{folder} must be publishable, but it has publish = false")

    package_json = json.loads((ROOT / "bindings/node/package.json").read_text(encoding="utf-8"))
    found["bindings/node/package.json"] = package_json["version"]
    lock = json.loads((ROOT / "bindings/node/package-lock.json").read_text(encoding="utf-8"))
    found["bindings/node/package-lock.json"] = lock["version"]
    found['bindings/node/package-lock.json packages[""]'] = lock["packages"][""]["version"]
    # napi-rs writes the version into the loader; the npm package ships the committed file.
    loader = (ROOT / "bindings/node/index.js").read_text(encoding="utf-8")
    versions = set(re.findall(r"\(bindingPackageVersion\) !== '([^']+)'", loader))
    found["bindings/node/index.js"] = versions.pop() if len(versions) == 1 else f"{sorted(versions)}"

    # The Python package takes its version from bindings/python/Cargo.toml.
    project = toml("bindings/python/pyproject.toml")["project"]
    if "version" not in project.get("dynamic", []):
        errors.append("bindings/python/pyproject.toml must take its version from Cargo.toml")

    for where, v in found.items():
        if v != version:
            errors.append(f"{where} has version {v}, expected {version}")

    if args.tag is not None:
        if args.tag != f"v{version}":
            errors.append(f"tag {args.tag} does not match version {version} (expected v{version})")
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        if not re.search(rf"^## \[{re.escape(version)}\]", changelog, re.MULTILINE):
            errors.append(f"CHANGELOG.md has no '## [{version}]' section")

    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    if errors:
        return 1
    print(version)
    return 0


if __name__ == "__main__":
    sys.exit(main())
