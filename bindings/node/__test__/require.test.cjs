// The module also loads with require() (CommonJS).

const { test } = require("node:test");
const assert = require("node:assert/strict");

test("require() exports stem, stemMany and analyze", () => {
  const oz = require("../index.js");
  assert.equal(typeof oz.stem, "function");
  assert.equal(typeof oz.stemMany, "function");
  assert.equal(typeof oz.analyze, "function");
  assert.equal(oz.stem("evler"), "ev");
  assert.deepEqual(oz.stemMany(["evler", "evde"]), ["ev", "ev"]);
});
