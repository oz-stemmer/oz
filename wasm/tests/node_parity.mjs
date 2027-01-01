// Check the built package from JavaScript: the same .wasm file and glue code that a web page
// loads must give the same stems as the `oz` command.
//
// The Rust tests in cli_parity.rs call the functions inside WebAssembly. This script goes
// through the JavaScript side as well, where words are converted between JavaScript strings
// and UTF-8.
//
//   wasm-pack build wasm --target web --profile wasm-release
//   node wasm/tests/node_parity.mjs wasm/pkg target/cli-answers.tsv

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [pkgDir, answersPath] = process.argv.slice(2);
if (!pkgDir || !answersPath) {
  console.error("usage: node node_parity.mjs <wasm-pack output folder> <cli-answers.tsv>");
  process.exit(2);
}

const glue = await import(pathToFileURL(resolve(pkgDir, "oz_wasm.js")).href);
glue.initSync({ module: readFileSync(join(pkgDir, "oz_wasm_bg.wasm")) });

const answers = readFileSync(answersPath, "utf8")
  .split("\n")
  .filter((line) => line !== "")
  .map((line) => {
    const [word, normal, aggressive] = line.split("\t");
    return { word, normal, aggressive };
  });
const words = answers.map((a) => a.word);

const checks = [
  ["stem(word)", words.map((w) => glue.stem(w)), "normal"],
  ["stem(word, false)", words.map((w) => glue.stem(w, false)), "normal"],
  ["stem(word, true)", words.map((w) => glue.stem(w, true)), "aggressive"],
  ["stemMany(words)", glue.stemMany(words), "normal"],
  ["stemMany(words, false)", glue.stemMany(words, false), "normal"],
  ["stemMany(words, true)", glue.stemMany(words, true), "aggressive"],
];

let failed = 0;
for (const [name, got, column] of checks) {
  const wrong = answers.filter((a, i) => got[i] !== a[column]);
  if (got.length !== answers.length || wrong.length > 0) {
    failed += 1;
    console.error(`FAIL ${name}: ${wrong.length} of ${answers.length} words differ`);
    for (const a of wrong.slice(0, 20)) {
      console.error(`  ${a.word}: command ${a[column]}, wasm ${got[answers.indexOf(a)]}`);
    }
  } else {
    console.log(`ok   ${name}: ${answers.length} of ${answers.length} words match the command`);
  }
}
console.log(`version() = ${glue.version()}`);
process.exit(failed === 0 ? 0 : 1);
