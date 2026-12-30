// ==========================================================================
// KELORIN / Highlighting
//
// File     : tests/editor-scopes.cjs
// Purpose  : Verify the scopes the shared grammar gives to real source.
// Contract : Needs no network and no package. When KELORIN_GRAMMAR_MODULES
//            names a folder with a full grammar engine, the built-in test
//            engine is also compared with it on every source file.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const assert = require("assert/strict");
const fs = require("fs");
const path = require("path");
const { Engine } = require("./editor-engine.cjs");
const { readBuiltins, readKeywords } = require("../integrations/grammars/sync.cjs");

const root = path.resolve(__dirname, "..");
const grammarFile = path.join(root, "integrations/grammars/kelorin.tmLanguage.json");
const engine = new Engine(JSON.parse(fs.readFileSync(grammarFile, "utf8")));
const builtins = new Set(readBuiltins().map((item) => item.name));

/** Expect the text between « and » to have a scope and no other of its kind. */
function expectScope(marked, scope) {
  const start = marked.indexOf("«");
  const end = marked.indexOf("»") - 1;
  const source = marked.replace(/[«»]/g, "");
  const line = source.slice(0, start).split("\n").length - 1;
  const column = start - (source.lastIndexOf("\n", start - 1) + 1);
  const covered = engine
    .tokenize(source)
    [line].filter((t) => t.start < column + end - start && t.start + t.text.length > column);
  assert(covered.length > 0, marked);
  for (const token of covered) {
    const innermost = token.scopes[token.scopes.length - 1];
    assert(
      token.scopes.some((name) => name.startsWith(scope)),
      `${marked}\nexpected ${scope}, found ${innermost}`
    );
  }
}

const EXPECTATIONS = [
  ["«fn» add(a) {}", "storage.type.function"],
  ["fn «add»(a) {}", "entity.name.function.kelorin"],
  ["fn add(a, «b») {}", "variable.parameter"],
  ["fn add(a,\n    «b») {}", "variable.parameter"],
  ["fn add(a) { «a»; }", "source.kelorin"],
  ["fn broken(\n{ «return»; }", "keyword.control"],
  ["«let» total = 1;", "storage.type"],
  ["let «total» = 1;", "variable.other.constant"],
  ["var «total» = 1;", "variable.other.readwrite"],
  ["«export» fn f() {}", "storage.modifier"],
  ["«import» \"a.kn\" as a;", "keyword.control.import"],
  ["import «\"a.kn\"» as a;", "string.quoted.double"],
  ["import \"a.kn\" «as» a;", "keyword.control.import"],
  ["import \"a.kn\" as «a»;", "entity.name.namespace"],
  ["a = «true»;", "constant.language"],
  ["a = «42»;", "constant.numeric.integer"],
  ["a = «1.5»;", "constant.numeric.float"],
  ["a = «2e10»;", "constant.numeric.float"],
  ["a = «2.5E-3»;", "constant.numeric.float"],
  ["a = «1».b;", "constant.numeric.integer"],
  ["\"a«\\n»b\"", "constant.character.escape"],
  ["\"a«\\\"»b\"", "constant.character.escape"],
  ["\"a«\\q»b\"", "invalid.illegal.escape"],
  ["\"open\n«let» a = 1;", "storage.type"],
  ["\"«// not a comment»\"", "string.quoted.double"],
  ["a; «// \"note\" let»", "comment.line"],
  ["«print»(1);", "support.function.builtin"],
  ["«map» (1);", "support.function.builtin"],
  ["«bytes»([1]);", "support.function.builtin"],
  ["«add»(1);", "entity.name.function.call"],
  ["tools.«print»(1);", "entity.name.function.member"],
  ["tools.«limit»;", "variable.other.member"],
  ["let a = {\"k\"«:» 1};", "punctuation.separator.key-value"],
  ["a «==» b;", "keyword.operator.comparison"],
  ["a «=» b;", "keyword.operator.assignment"],
  ["a «&&» b;", "keyword.operator.logical"],
  ["a «%» b;", "keyword.operator.arithmetic"],
];

/** Names that merely look like something else keep the plain scope. */
const PLAIN = ["value42", "format", "iffy", "text", "list", "result", "truth", "print"];

function checkExpectations() {
  EXPECTATIONS.forEach(([source, scope]) => expectScope(source, scope));
  for (const name of PLAIN) {
    const token = engine.tokenize(`a + ${name};`)[0].find((item) => item.text.includes(name));
    assert.deepEqual(token.scopes, ["source.kelorin"], name);
  }
  for (const name of builtins) expectScope(`«${name}»(`, "support.function.builtin");
  for (const word of readKeywords()) {
    const [token] = engine.tokenize(`${word} `)[0];
    assert.match(token.scopes.at(-1), /^(keyword|storage|constant)\./, word);
  }
  console.log(`PASS: ${EXPECTATIONS.length} scope expectations, every keyword and builtin.`);
}

function sourceFiles() {
  return fs
    .readdirSync(root, { recursive: true })
    .filter((file) => file.endsWith(".kn") && !/^(build|\.git)\//.test(file))
    .sort();
}

/** Split source independently of the grammar. */
const WORD = /\/\/.*|"(?:\\.|[^"\\\n])*"|\d[\d.]*(?:[eE][+-]?\d+)?|[A-Za-z_]\w*/g;

function checkWord(match, source, scopes, keywords) {
  const word = match[0];
  const before = source.slice(0, match.index).trimEnd().at(-1);
  const called = /^\s*\(/.test(source.slice(match.index + word.length));
  const has = (part) => scopes.some((scope) => scope.startsWith(part));
  if (word.startsWith("//")) return has("comment.");
  if (word.startsWith("\"")) return has("string.");
  if (/^\d/.test(word)) return has("constant.numeric");
  if (keywords.has(word)) return has("keyword.") || has("storage.") || has("constant.");
  if (before !== "." && builtins.has(word) && called) return has("support.function");
  return !has("comment.") && !has("string.") && !has("keyword.") && !has("storage.");
}

function checkSources(files) {
  const keywords = new Set(readKeywords());
  for (const file of files) {
    const source = fs.readFileSync(path.join(root, file), "utf8");
    const lines = engine.tokenize(source);
    const starts = source.split("\n").map(((at) => (line) => (at += line.length + 1) - line.length - 1)(0));
    let line = 0;
    for (const match of source.matchAll(WORD)) {
      while (starts[line + 1] <= match.index) line += 1;
      const column = match.index - starts[line];
      const token = lines[line].find((t) => t.start + t.text.length > column);
      const message = `${file}:${line + 1}:${column + 1} ${match[0]} ${token.scopes}`;
      assert(checkWord(match, source, token.scopes, keywords), message);
      assert(!token.scopes.some((scope) => scope.startsWith("invalid.")), message);
    }
  }
  console.log(`PASS: highlighting of ${files.length} source files.`);
}

async function compareEngines(files, modules) {
  const load = (name) => require(path.join(path.resolve(modules), name));
  const textmate = load("vscode-textmate");
  const patterns = load("vscode-oniguruma");
  const binary = path.join(path.resolve(modules), "vscode-oniguruma/release/onig.wasm");
  await patterns.loadWASM(fs.readFileSync(binary).buffer);
  const registry = new textmate.Registry({
    onigLib: Promise.resolve({
      createOnigScanner: (sources) => new patterns.OnigScanner(sources),
      createOnigString: (text) => new patterns.OnigString(text),
    }),
    loadGrammar: async () =>
      textmate.parseRawGrammar(fs.readFileSync(grammarFile, "utf8"), grammarFile),
  });
  const grammar = await registry.loadGrammar("source.kelorin");
  const samples = files.map((file) => fs.readFileSync(path.join(root, file), "utf8"));
  samples.push(...EXPECTATIONS.map(([source]) => source.replace(/[«»]/g, "")));
  for (const source of samples) {
    const ours = engine.tokenize(source);
    let state = null;
    source.split("\n").forEach((line, index) => {
      const result = grammar.tokenizeLine(line, state);
      state = result.ruleStack;
      const theirs = new Array(line.length);
      result.tokens.forEach((t) => theirs.fill(t.scopes.join(" "), t.startIndex, t.endIndex));
      const flat = ours[index].flatMap((t) => [...t.text].flatMap((c) => Array(c.length).fill(t.scopes.join(" "))));
      assert.deepEqual(flat, theirs, line);
    });
  }
  console.log(`PASS: the test engine agrees with a full engine on ${samples.length} texts.`);
}

async function main() {
  const files = sourceFiles();
  checkExpectations();
  checkSources(files);
  const modules = process.env.KELORIN_GRAMMAR_MODULES;
  if (modules) await compareEngines(files, modules);
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
