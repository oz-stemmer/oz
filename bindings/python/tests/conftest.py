"""Shared helpers for the oz_stemmer tests."""

import os
import subprocess
import sys
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[3]
CORPUS = REPO_ROOT / "data" / "test-corpus" / "ground-truth.tsv"


def load_corpus():
    """Read (word, expected_stem) pairs the same way scripts/eval_accuracy.py does."""
    pairs = []
    with open(CORPUS, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split("\t")
            if len(parts) >= 2:
                pairs.append((parts[0], parts[1]))
    return pairs


def find_cli():
    """Path to the `oz` command-line tool, or None.

    If OZ_CLI is set, the tool must exist there: CI sets it so that the
    comparison with the CLI can never be skipped by mistake.
    """
    exe = "oz.exe" if sys.platform == "win32" else "oz"
    env = os.environ.get("OZ_CLI")
    if env:
        path = Path(env)
        if not path.is_file():
            pytest.fail(f"OZ_CLI={env} does not exist")
        return path
    path = REPO_ROOT / "target" / "release" / exe
    return path if path.is_file() else None


def run_cli(cli, words, aggressive=False):
    """Stem `words` with the CLI, one word per line, and return its answers."""
    args = [str(cli)] + (["--aggressive"] if aggressive else [])
    data = "\n".join(words).encode("utf-8")
    out = subprocess.run(args, input=data, capture_output=True, check=True).stdout
    return out.decode("utf-8").splitlines()


@pytest.fixture(scope="session")
def corpus():
    pairs = load_corpus()
    assert len(pairs) >= 200, f"only {len(pairs)} pairs in {CORPUS}"
    return pairs


@pytest.fixture(scope="session")
def cli_stem():
    """A function that stems a list of words with the CLI."""
    path = find_cli()
    if path is None:
        pytest.skip(
            "oz CLI not found: run `cargo build --release -p oz-cli` at the "
            "repository root, or set OZ_CLI"
        )

    def stem_with_cli(words, aggressive=False):
        out = run_cli(path, words, aggressive=aggressive)
        assert len(out) == len(words), "the CLI must print one line per word"
        return out

    return stem_with_cli
