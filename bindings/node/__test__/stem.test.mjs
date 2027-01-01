// Tests of the Node.js functions on their own (no `oz` command needed).

import { test } from "node:test";
import assert from "node:assert/strict";

import { analyze, stem, stemMany } from "../index.js";
import { loadGroundTruth } from "./helpers.mjs";

const words = loadGroundTruth().map((p) => p.word);

test("README examples", () => {
  assert.equal(stem("evler"), "ev");
  assert.equal(stem("kitaplardan"), "kitaplar");
  assert.equal(stem("kitaplardan", { aggressive: true }), "kitap");
});

test("missing options mean the default mode", () => {
  for (const w of words) {
    const d = stem(w);
    assert.equal(stem(w, undefined), d);
    assert.equal(stem(w, null), d);
    assert.equal(stem(w, {}), d);
    assert.equal(stem(w, { aggressive: false }), d);
  }
});

test("stemMany gives the same answers as stem, in both modes", () => {
  assert.deepEqual(stemMany(words), words.map((w) => stem(w)));
  const opts = { aggressive: true };
  assert.deepEqual(stemMany(words, opts), words.map((w) => stem(w, opts)));
});

test("Turkish casing: I is ı and İ is i", () => {
  // A plain toLowerCase() would turn KAPILAR into "kapilar".
  assert.equal(stem("KAPILAR"), "kapı");
  assert.equal(stem("IŞIKLAR"), "ışık");
  assert.equal(stem("İPLER"), "ip");
  assert.equal(stem("EVLER"), "ev");
  assert.equal(stem("ÇİÇEKLER"), "çiçek");
  assert.equal(analyze("KAPILAR").input, "kapılar");
});

test("Turkish upper-case words give the same stem as lower-case words", () => {
  for (const w of words) {
    const upper = w.toLocaleUpperCase("tr-TR");
    assert.equal(stem(upper), stem(w), `${upper} vs ${w}`);
    assert.equal(stem(upper, { aggressive: true }), stem(w, { aggressive: true }), upper);
  }
});

test("empty and blank input", () => {
  assert.equal(stem(""), "");
  assert.equal(stem("   "), "");
  assert.equal(stem(" \t evler \n"), "ev");
  assert.deepEqual(stemMany([]), []);
  assert.deepEqual(stemMany(["", "evler", " "]), ["", "ev", ""]);
  assert.deepEqual(analyze(""), { input: "", stem: "", suffixes: [], confidence: 1 });
});

test("long input is returned unchanged", () => {
  const huge = "a".repeat(1_000_000);
  assert.equal(stem(huge), huge);
  assert.equal(stem(huge, { aggressive: true }), huge);
  // The limit is 64 bytes: 63 bytes are stemmed, 68 bytes are not.
  const short = "kitap".repeat(12) + "lar";
  const long = "kitap".repeat(13) + "lar";
  assert.equal(Buffer.byteLength(short), 63);
  assert.equal(stem(short), "kitap".repeat(12));
  assert.equal(stem(long), long);
});

test("a large batch works and keeps the order", () => {
  const many = Array.from({ length: 200_000 }, (_, i) => words[i % words.length]);
  const out = stemMany(many);
  assert.equal(out.length, many.length);
  const single = words.map((w) => stem(w));
  out.forEach((s, i) => assert.equal(s, single[i % words.length]));
});

test("other scripts and emoji do not throw", () => {
  for (const w of ["😀evler", "évler", "Straße", "日本語", "ev-ler", "123", "evler😀"]) {
    assert.equal(typeof stem(w), "string");
    assert.equal(typeof stem(w, { aggressive: true }), "string");
  }
});

test("analyze matches stem and lists the removed suffixes", () => {
  assert.deepEqual(analyze("evler"), {
    input: "evler",
    stem: "ev",
    suffixes: [{ surface: "ler", label: "Plural" }],
    confidence: 0.595,
  });
  for (const w of words) {
    const a = analyze(w, { aggressive: true });
    assert.equal(a.stem, stem(w, { aggressive: true }));
    assert.ok(a.confidence >= 0 && a.confidence <= 1);
  }
});

test("wrong argument types throw", () => {
  assert.throws(() => stem(5), { code: "StringExpected" });
  assert.throws(() => stem(), { code: "StringExpected" });
  assert.throws(() => stemMany("evler"), { code: "ArrayExpected" });
  assert.throws(() => stemMany(["evler", 5]), { code: "StringExpected" });
  assert.throws(() => stem("evler", { aggressive: "yes" }), { code: "BooleanExpected" });
});
