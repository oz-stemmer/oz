// Shared helpers for the tests and the speed check.

import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const repoRoot = join(here, "..", "..", "..");

/** The word and expected-stem pairs, read the same way as scripts/eval_accuracy.py. */
export function loadGroundTruth() {
  const path = join(repoRoot, "data", "test-corpus", "ground-truth.tsv");
  const pairs = [];
  for (const raw of readFileSync(path, "utf8").split("\n")) {
    const line = raw.trim();
    if (!line || line.startsWith("#")) continue;
    const parts = line.split("\t");
    if (parts.length >= 2) pairs.push({ word: parts[0], expected: parts[1] });
  }
  return pairs;
}

/**
 * Path of the `oz` command: $OZ_CLI, or target/release/oz, or target/debug/oz.
 * Returns null when none is built.
 */
export function findCli() {
  if (process.env.OZ_CLI) return process.env.OZ_CLI;
  const exe = process.platform === "win32" ? "oz.exe" : "oz";
  for (const profile of ["release", "debug"]) {
    const path = join(repoRoot, "target", profile, exe);
    if (existsSync(path)) return path;
  }
  return null;
}

/** Run the `oz` command on the words (one per line) and return its output lines. */
export function runCli(cli, words, args = []) {
  const result = spawnSync(cli, args, {
    input: words.join("\n") + "\n",
    encoding: "utf8",
    maxBuffer: 1 << 30,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`oz exited with ${result.status}: ${result.stderr}`);
  }
  const lines = result.stdout.split(/\r?\n/);
  if (lines.at(-1) === "") lines.pop();
  return lines;
}
