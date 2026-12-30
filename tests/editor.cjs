// ==========================================================================
// KELORIN / Editor package
//
// File     : tests/editor.cjs
// Purpose  : Verify the contract of the editor package and of every file
//            generated from the language sources.
// Scope    : Declarations only; tests/editor-client.cjs runs the code.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const assert = require("assert/strict");
const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { readBuiltins, readKeywords, staleFiles } = require("../integrations/grammars/sync.cjs");

const root = path.resolve(__dirname, "..");
const editors = path.join(root, "integrations/editors");
const readText = (file) => fs.readFileSync(path.join(root, file), "utf8");
const readJson = (file) => JSON.parse(readText(file));
const manifest = readJson("integrations/editors/package.json");
const { contributes } = manifest;

function checkManifest() {
  const isFile = (file) => assert(fs.statSync(path.join(editors, file)).isFile(), file);
  const [language] = contributes.languages;
  assert.equal(language.id, "kelorin");
  assert.deepEqual(language.extensions, [".kn"]);
  [manifest.main, manifest.icon, language.configuration, language.icon.light, language.icon.dark]
    .concat(contributes.grammars.map((item) => item.path))
    .concat(contributes.snippets.map((item) => item.path))
    .concat(contributes.iconThemes.map((item) => item.path))
    .forEach(isFile);

  // Starting a program is only allowed after the user trusts the workspace.
  const { untrustedWorkspaces } = manifest.capabilities;
  assert.equal(untrustedWorkspaces.supported, "limited");
  assert.deepEqual(untrustedWorkspaces.restrictedConfigurations, ["kelorin.executable"]);
  assert(manifest.activationEvents.includes("onLanguage:kelorin"));
  assert(!manifest.activationEvents.includes("onStartupFinished"));

  const code = fs.readFileSync(path.join(editors, manifest.main), "utf8");
  const commands = contributes.commands.map(({ command }) => command);
  assert.equal(new Set(commands).size, commands.length, "a command is listed twice");
  for (const { command } of contributes.commands) {
    assert(code.includes(`registerCommand("${command}"`), `${command} is not implemented`);
  }
}

function checkVersions() {
  const { version } = manifest;
  assert.equal(readJson("integrations/grammars/package.json").version, version);
  assert.equal(readJson("integrations/tree/tree-sitter.json").metadata.version, version);
  const listing = readText("integrations/editors/Packaging/extension.vsixmanifest");
  assert(listing.includes(`Id="kelorin-language" Version="${version}"`));
  assert(readText("integrations/lisp/kelorin-mode.el").includes(`;; Version: ${version}\n`));
}

function checkIcons() {
  for (const { path: file } of contributes.iconThemes) {
    const theme = readJson(path.join("integrations/editors", file));
    const icon = theme.iconDefinitions[theme.fileExtensions.kn];
    assert(icon, `${file} has no icon for .kn`);
    assert.equal(theme.languageIds.kelorin, theme.fileExtensions.kn);
    const fonts = theme.fonts.flatMap((font) => font.src.map((source) => source.path));
    const images = Object.values(theme.iconDefinitions).map((item) => item.iconPath);
    for (const used of [...fonts, ...images.filter(Boolean)]) {
      assert(fs.existsSync(path.join(editors, used)), `${file}: ${used}`);
    }
  }
}

function checkGeneratedFiles() {
  const { changed, left } = staleFiles();
  const names = [...changed.map(([file]) => file), ...left];
  assert.deepEqual(names, [], "Run: node integrations/grammars/sync.cjs");
  const copies = ["grammars", "editors"].map((folder) =>
    readText(`integrations/${folder}/kelorin.tmLanguage.json`)
  );
  assert.equal(copies[0], copies[1], "the two grammar copies differ");
}

/** Every highlighter must know every word of the language. */
function checkVocabulary() {
  const words = [...readKeywords(), ...readBuiltins().map((item) => item.name)];
  const files = [
    "integrations/grammars/kelorin.tmLanguage.json",
    "integrations/modal/syntax/kelorin.vim",
    "integrations/lisp/kelorin-mode.el",
    "integrations/desktop/kelorin.lang",
    "integrations/desktop/kelorin.xml",
  ];
  for (const file of files) {
    const known = new Set(readText(file).match(/[A-Za-z_]\w*/g));
    // The grammar writes `\b` directly before the first word of a list.
    const missing = words.filter((word) => !known.has(word) && !known.has(`b${word}`));
    assert.deepEqual(missing, [], file);
  }
  const queries = readText("integrations/tree/queries/highlights.scm");
  const tree = readText("integrations/tree/grammar.js") + queries;
  assert.deepEqual(words.filter((word) => !tree.includes(`"${word}"`)), []);
}

function checkEditingRules() {
  const config = readJson("integrations/editors/language-configuration.json");
  assert.equal(config.comments.lineComment, "//");
  for (const pair of ["{}", "()", "[]"]) {
    assert(config.brackets.some((item) => item.join("") === pair), pair);
  }
  for (const pair of ["{}", "()", "[]", '""']) {
    const rule = config.autoClosingPairs.find((item) => item.open + item.close === pair);
    assert.deepEqual(rule.notIn, ["string", "comment"], pair);
  }

  const { increaseIndentPattern, decreaseIndentPattern } = config.indentationRules;
  const opens = new RegExp(increaseIndentPattern);
  for (const line of ["fn a() {", "  } else { // note", 'if (a == "}") {', "let m = {"]) {
    assert(opens.test(line), line);
  }
  for (const line of ['print("{', 'print("{");', "// {", "a / b; // {", "{ a; }"]) {
    assert(!opens.test(line), line);
  }
  assert(new RegExp(decreaseIndentPattern).test("    } else {"));

  const words = 'let total_2 = 1.5e-3 + map["é"];'.match(new RegExp(config.wordPattern, "g"));
  assert.deepEqual(words, ["let", "total_2", "1.5e-3", "map"]);
  const [comment] = config.onEnterRules;
  assert(new RegExp(comment.beforeText).test("  // first"));
  assert(!new RegExp(comment.beforeText).test('  print("//'));
  assert(new RegExp(config.folding.markers.start).test("// #region Setup"));
}

/** Each snippet with its default text must be accepted by the compiler. */
function checkSnippets() {
  const compiler = process.env.KELORIN_TEST_EXECUTABLE || path.join(root, "build/kelorin");
  const snippets = Object.entries(readJson("integrations/editors/snippets.json"));
  const prefixes = snippets.map(([, item]) => item.prefix);
  assert.equal(new Set(prefixes).size, prefixes.length);
  for (const needed of ["main", "for", "map", "import", "result"]) {
    assert(prefixes.includes(needed), needed);
  }
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "kelorin-snippets-"));
  try {
    fs.writeFileSync(path.join(folder, "module.kn"), "");
    for (const [name, item] of snippets) {
      const text = item.body
        .join("\n")
        .replace(/\$\{\d+:([^}]*)\}/g, "$1")
        .replace(/\$\{?\d+\}?/g, "");
      const file = path.join(folder, "snippet.kn");
      const output = path.join(folder, "snippet.kbc");
      fs.writeFileSync(file, `${text}\n`);
      try {
        // Placeholders name things that do not exist, so only the syntax counts.
        execFileSync(compiler, ["compile", file, "-o", output], { stdio: "pipe" });
        fs.rmSync(output);
      } catch (error) {
        assert.fail(`${name}: ${error.stderr}`);
      }
    }
  } finally {
    fs.rmSync(folder, { recursive: true });
  }
}

/** The installable package must hold exactly the current sources. */
function checkPackage() {
  const archive = path.join(root, "Packages/Kelorin-Language.vsix");
  const unzip = (...args) => execFileSync("unzip", args, { maxBuffer: 1 << 26 });
  const names = String(unzip("-Z1", archive)).trim().split("\n");
  const files = names.filter((name) => !name.endsWith("/"));
  const source = (name) =>
    name.startsWith("extension/")
      ? path.join(editors, name.slice("extension/".length))
      : path.join(editors, "Packaging", name);
  for (const name of files) {
    const pattern = name.replace(/[[\]]/g, "\\$&");
    assert(
      unzip("-p", archive, pattern).equals(fs.readFileSync(source(name))),
      `${name} is out of date. Run: make editor-package`
    );
  }
  const scripts = fs.readdirSync(editors).filter((name) => name.endsWith(".js"));
  const icons = fs.readdirSync(path.join(editors, "Icons")).map((name) => `Icons/${name}`);
  for (const name of [...scripts, ...icons, "package.json", "kelorin.tmLanguage.json"]) {
    assert(files.includes(`extension/${name}`), `the package lacks ${name}`);
  }
}

checkManifest();
checkVersions();
checkIcons();
console.log("PASS: package declarations, versions, icons, and workspace trust.");
checkGeneratedFiles();
checkVocabulary();
console.log(`PASS: ${readBuiltins().length} builtins and ${readKeywords().length} keywords in every highlighter; one grammar source.`);
checkEditingRules();
checkSnippets();
console.log("PASS: editing rules and compilable snippets.");
checkPackage();
console.log("PASS: the installable package matches its sources.");
