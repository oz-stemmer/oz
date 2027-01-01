// Speed check: words per second for stem() in a loop and for one stemMany() call.
//
//   npm run bench                      # 1,000,000 words, 5 runs, median shown
//   WORDS=200000 RUNS=3 npm run bench
//
// The words are the 218 words of data/test-corpus/ground-truth.tsv, repeated.
// If the oz command is built (see __test__/helpers.mjs), it is timed on the
// same words too, for comparison. Its time includes starting the process and
// writing the output.

import os from "node:os";
import { performance } from "node:perf_hooks";

import { stem, stemMany } from "../index.js";
import { findCli, loadGroundTruth, runCli } from "../__test__/helpers.mjs";

const N = Number(process.env.WORDS ?? 1_000_000);
const RUNS = Number(process.env.RUNS ?? 5);

const base = loadGroundTruth().map((p) => p.word);
const words = Array.from({ length: N }, (_, i) => base[i % base.length]);

function median(xs) {
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
}

function measure(label, fn) {
  fn(); // warm-up
  const seconds = [];
  for (let r = 0; r < RUNS; r++) {
    const t0 = performance.now();
    fn();
    seconds.push((performance.now() - t0) / 1000);
  }
  const rate = N / median(seconds);
  const range = seconds.map((s) => (N / s / 1e6).toFixed(2)).join(", ");
  console.log(`${label.padEnd(34)} ${(rate / 1e6).toFixed(2)} million words/s   (runs: ${range})`);
  return rate;
}

console.log(`${N.toLocaleString("en-US")} words, ${RUNS} runs, median`);
console.log(`Node ${process.version}, ${os.cpus()[0].model}, ${os.platform()}-${os.arch()}`);
console.log(`load average at start: ${os.loadavg().map((x) => x.toFixed(1)).join(" ")}`);
console.log();

let sink = 0;
measure("stem() in a loop", () => {
  for (let i = 0; i < N; i++) sink += stem(words[i]).length;
});
const aggressive = { aggressive: true };
measure("stem() in a loop, aggressive", () => {
  for (let i = 0; i < N; i++) sink += stem(words[i], aggressive).length;
});
measure("stemMany(), one call", () => {
  sink += stemMany(words).length;
});
measure("stemMany(), one call, aggressive", () => {
  sink += stemMany(words, aggressive).length;
});

const cli = findCli();
if (cli) {
  measure("oz command, same words", () => {
    sink += runCli(cli, words).length;
  });
} else {
  console.log("oz command not built: skipped");
}

if (sink === 0) console.log("(unused)");
