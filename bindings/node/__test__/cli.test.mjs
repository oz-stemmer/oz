// The Node.js module must give the same answers as the `oz` command.
//
// Build the command first:  cargo build --release -p oz-cli   (from the repository root)
// or point OZ_CLI at it. Without it these tests are skipped, unless
// OZ_REQUIRE_CLI=1 is set (CI sets it), then they fail.

import { test } from "node:test";
import assert from "node:assert/strict";

import { analyze, stem, stemMany } from "../index.js";
import { findCli, loadGroundTruth, runCli } from "./helpers.mjs";

const cli = findCli();
if (!cli && process.env.OZ_REQUIRE_CLI === "1") {
  throw new Error("OZ_REQUIRE_CLI=1 but the oz command was not found; build it or set OZ_CLI");
}
const skip = cli ? false : "oz command not built (cargo build --release -p oz-cli)";

const pairs = loadGroundTruth();
const words = pairs.map((p) => p.word);

// Words that test casing, trimming, the 64-byte limit and unusual characters.
// No empty words: the command skips empty lines.
const extra = [
  "KAPILAR",
  "IŞIKLAR",
  "İPLER",
  "EVLER",
  "ÇİÇEKLER",
  "ÖĞRETMENLERDEN",
  "İstanbul",
  "ISTANBUL",
  "  evde  ",
  "kitap".repeat(12) + "lar",
  "kitap".repeat(13) + "lar",
  "a".repeat(10_000),
  "😀evler",
  "évler",
  "日本語",
  "123",
];

for (const [mode, args, opts] of [
  ["default", [], {}],
  ["aggressive", ["--aggressive"], { aggressive: true }],
]) {
  test(`ground-truth.tsv: same stems as the oz command (${mode})`, { skip }, (t) => {
    const expected = runCli(cli, words, args);
    assert.equal(expected.length, words.length);
    assert.deepEqual(stemMany(words, opts), expected);
    assert.deepEqual(words.map((w) => stem(w, opts)), expected);

    const correct = expected.filter((s, i) => s === pairs[i].expected).length;
    t.diagnostic(`${mode}: ${correct} of ${pairs.length} stems equal the expected stem`);
  });

  test(`casing, long and unusual words: same stems as the oz command (${mode})`, { skip }, () => {
    const expected = runCli(cli, extra, args);
    assert.deepEqual(stemMany(extra, opts), expected);
  });

  test(`analyze: same input, stem and confidence as oz --json (${mode})`, { skip }, () => {
    const lines = runCli(cli, [...words, ...extra], ["--json", ...args]);
    [...words, ...extra].forEach((w, i) => {
      const fromCli = JSON.parse(lines[i]);
      const a = analyze(w, opts);
      assert.equal(a.input, fromCli.input, w);
      assert.equal(a.stem, fromCli.stem, w);
      assert.equal(Number(a.confidence.toFixed(3)), fromCli.confidence, w);
    });
  });
}
