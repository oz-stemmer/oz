// Gets the npm packages ready to pack. Used by the release workflow; it changes files in place.
//
//   node scripts/release/npm_packages.mjs node bindings/node
//     After `napi create-npm-dirs` and `napi artifacts`: checks that each platform folder in
//     bindings/node/npm/ holds its .node file, lists the platform packages as optional
//     dependencies of the main package `oz-stemmer`, and removes `"private": true`, which
//     keeps the main package from being published by accident from a checkout.
//
//   node scripts/release/npm_packages.mjs wasm wasm/pkg
//     After `wasm-pack build`: renames the package to `oz-stemmer-wasm` and fills in its
//     details.
//
// Both also copy LICENSE, NOTICE, LICENSE-TRmorph and THIRD-PARTY-NOTICES.txt into every
// package and list them in "files": the packages hold the built-in word list and code from
// other projects, so they must carry those notices.

import { copyFileSync, existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const LICENCE_FILES = {
  LICENSE: "LICENSE",
  NOTICE: "NOTICE",
  "LICENSE-TRmorph": "crates/oz-dict/data-open/LICENSE-TRmorph",
  "THIRD-PARTY-NOTICES.txt": "docs/THIRD-PARTY-NOTICES.txt",
};
const REPOSITORY = "git+https://github.com/oz-stemmer/oz.git";

function fail(message) {
  console.error(`error: ${message}`);
  process.exit(1);
}

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

function writeJson(path, value) {
  writeFileSync(path, JSON.stringify(value, null, 2) + "\n");
}

// Copies the licence files into `dir` (replacing a link or an older copy) and lists them.
function addLicences(dir, pkg) {
  for (const [name, source] of Object.entries(LICENCE_FILES)) {
    rmSync(join(dir, name), { force: true });
    copyFileSync(join(ROOT, source), join(dir, name));
  }
  pkg.files = [...new Set([...(pkg.files ?? []), ...Object.keys(LICENCE_FILES)])];
}

function node(dir) {
  const rootJson = join(dir, "package.json");
  const root = readJson(rootJson);
  const npmDir = join(dir, "npm");
  if (!existsSync(npmDir)) fail(`${npmDir} is missing; run napi create-npm-dirs first`);

  const platforms = readdirSync(npmDir, { withFileTypes: true }).filter((d) => d.isDirectory());
  const expected = root.napi?.targets?.length ?? 0;
  if (platforms.length !== expected) {
    fail(`${npmDir} has ${platforms.length} platform folders, package.json lists ${expected} targets`);
  }

  const optional = {};
  for (const { name } of platforms) {
    const folder = join(npmDir, name);
    const pkgPath = join(folder, "package.json");
    const pkg = readJson(pkgPath);
    if (pkg.version !== root.version) {
      fail(`${pkg.name} has version ${pkg.version}, expected ${root.version}`);
    }
    if (!pkg.main || !existsSync(join(folder, pkg.main))) {
      fail(`${folder} has no ${pkg.main}; download the build for ${name} first`);
    }
    addLicences(folder, pkg);
    writeJson(pkgPath, pkg);
    optional[pkg.name] = pkg.version;
  }

  delete root.private;
  root.optionalDependencies = optional;
  addLicences(dir, root);
  writeJson(rootJson, root);
  console.log(`${root.name} ${root.version} with ${Object.keys(optional).join(", ")}`);
}

function wasm(dir) {
  const pkgPath = join(dir, "package.json");
  if (!existsSync(pkgPath)) fail(`${pkgPath} is missing; run wasm-pack build first`);
  const pkg = readJson(pkgPath);
  const node = readJson(join(ROOT, "bindings/node/package.json"));
  if (pkg.version !== node.version) {
    fail(`the WebAssembly package has version ${pkg.version}, the Node.js one ${node.version}`);
  }
  pkg.name = "oz-stemmer-wasm";
  pkg.description = "Turkish stemmer with a Rust core, as WebAssembly for web pages and Node.js";
  pkg.repository = { type: "git", url: REPOSITORY, directory: "wasm" };
  pkg.homepage = "https://github.com/oz-stemmer/oz/tree/main/wasm";
  pkg.bugs = { url: "https://github.com/oz-stemmer/oz/issues" };
  pkg.keywords = ["turkish", "stemmer", "nlp", "morphology", "wasm", "webassembly"];
  for (const file of pkg.files ?? []) {
    if (!existsSync(join(dir, file))) fail(`${dir} has no ${file}`);
  }
  addLicences(dir, pkg);
  writeJson(pkgPath, pkg);
  console.log(`${pkg.name} ${pkg.version}: ${pkg.files.join(", ")}`);
}

const [command, dir] = process.argv.slice(2);
if (!dir) fail("usage: npm_packages.mjs node|wasm <folder>");
if (command === "node") node(resolve(dir));
else if (command === "wasm") wasm(resolve(dir));
else fail(`unknown command ${command}; use node or wasm`);
