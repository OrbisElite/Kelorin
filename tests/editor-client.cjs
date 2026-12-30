// ==========================================================================
// KELORIN / Editor client
//
// File     : tests/editor-client.cjs
// Purpose  : Run the editor extension against a stand-in editor API, with the
//            real language server and with servers that are missing or crash.
// Scope    : Cannot show that a real editor draws anything.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const assert = require("assert/strict");
const fs = require("fs");
const Module = require("module");
const os = require("os");
const path = require("path");
const { pathToFileURL } = require("url");

const root = path.resolve(__dirname, "..");
const editors = path.join(root, "integrations/editors");
const compiler = process.env.KELORIN_TEST_EXECUTABLE || path.join(root, "build/kelorin");
const { LanguageServer } = require(path.join(editors, "server.js"));

/** Wait for a condition; fail with its name instead of hanging. */
async function until(name, condition) {
  for (let waited = 0; waited < 15000; waited += 10) {
    if (condition()) return;
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
  assert.fail(`Timed out: ${name}`);
}

/** Just enough of the editor API to record what the extension does. */
function createEditor(settings, { trusted = true } = {}) {
  const editor = {
    settings: { "workbench.iconTheme": "plain", ...settings },
    events: {}, commands: {}, providers: {}, messages: [], updates: [], log: [],
    diagnostics: new Map(), documents: [], answer: undefined,
  };
  const disposable = { dispose() {} };
  const event = (name) => (listener) => ((editor.events[name] = listener), disposable);
  const provider = (name) => (_, item) => ((editor.providers[name] = item), disposable);
  const show = async (text, ...choices) => {
    editor.messages.push(text);
    return choices.includes(editor.answer) ? editor.answer : undefined;
  };
  const record = (...fields) =>
    class {
      constructor(...values) {
        fields.forEach((field, i) => (this[field] = values[i]));
      }
    };
  const uri = (text) => {
    const { protocol, pathname } = new URL(text);
    return { scheme: protocol.slice(0, -1), path: decodeURIComponent(pathname), toString: () => text };
  };
  editor.uri = uri;
  editor.api = {
    Range: record("startLine", "startCharacter", "endLine", "endCharacter"),
    Location: record("uri", "range"),
    Diagnostic: record("range", "message", "severity"),
    CompletionItem: record("label", "kind"),
    DocumentSymbol: record("name", "detail", "kind", "range", "selectionRange"),
    Hover: record("contents", "range"),
    MarkdownString: record("value"),
    SignatureHelp: record(),
    SignatureInformation: record("label", "documentation"),
    ParameterInformation: record("label"),
    ThemeColor: record("id"),
    TextEdit: { replace: (range, newText) => ({ range, newText }) },
    Uri: { parse: uri },
    ConfigurationTarget: { Global: 1 },
    commands: {
      registerCommand: (name, run) => ((editor.commands[name] = run), disposable),
      executeCommand: async (...args) => void editor.messages.push(args.join(" ")),
    },
    window: {
      createOutputChannel: () => ({ appendLine: (text) => editor.log.push(text), ...disposable }),
      showWarningMessage: show,
      showInformationMessage: show,
      registerFileDecorationProvider: (item) => ((editor.decorations = item), disposable),
    },
    languages: {
      createDiagnosticCollection: () => ({
        set: (at, items) => editor.diagnostics.set(String(at), items),
        delete: (at) => editor.diagnostics.delete(String(at)),
        clear: () => editor.diagnostics.clear(),
        ...disposable,
      }),
      registerCompletionItemProvider: provider("completion"),
      registerHoverProvider: provider("hover"),
      registerSignatureHelpProvider: provider("signature"),
      registerDocumentSymbolProvider: provider("symbols"),
      registerDefinitionProvider: provider("definition"),
      registerReferenceProvider: provider("references"),
      registerDocumentFormattingEditProvider: provider("formatting"),
    },
    workspace: {
      isTrusted: trusted,
      textDocuments: editor.documents,
      getConfiguration: (section) => ({
        get: (key, fallback) => editor.settings[`${section}.${key}`] ?? fallback,
        update: async (key, value) => {
          editor.updates.push(`${section}.${key}`);
          editor.settings[`${section}.${key}`] = value;
        },
      }),
      onDidOpenTextDocument: event("open"),
      onDidChangeTextDocument: event("change"),
      onDidSaveTextDocument: event("save"),
      onDidCloseTextDocument: event("close"),
      onDidGrantWorkspaceTrust: event("trust"),
      onDidChangeConfiguration: event("configuration"),
    },
  };
  return editor;
}

/** Load a fresh copy of the extension that sees the given editor. */
function activate(editor) {
  for (const file of Object.keys(require.cache)) {
    if (file.startsWith(editors)) delete require.cache[file];
  }
  const load = Module._load;
  Module._load = (name, ...rest) => (name === "vscode" ? editor.api : load(name, ...rest));
  let extension;
  try {
    extension = require(path.join(editors, "extension.js"));
  } finally {
    Module._load = load;
  }
  const state = new Map();
  extension.activate({
    subscriptions: [],
    extension: { packageJSON: { version: "test" } },
    globalState: { get: (key) => state.get(key), update: async (key, value) => state.set(key, value) },
  });
  return extension;
}

function addDocument(editor, file, text) {
  const document = {
    uri: editor.uri(pathToFileURL(file).href), languageId: "kelorin", version: 1, text,
    getText: () => document.text,
  };
  editor.documents.push(document);
  return document;
}

const started = (editor) => editor.log.filter((line) => line.startsWith("Starting")).length;
const changed = (key) => ({ affectsConfiguration: (name) => name === key });

async function testFeatures(folder) {
  fs.writeFileSync(path.join(folder, "tools.kn"), "// Doubles.\nexport fn twice(value) { return value * 2; }\n");
  const editor = createEditor({ "kelorin.executable": compiler });
  const file = path.join(folder, "main é.kn");
  const document = addDocument(editor, file, 'import "tools.kn" as tools;\nlet = 1;\n');
  const key = document.uri.toString();
  const extension = activate(editor);
  await until("first diagnostics", () => editor.diagnostics.get(key)?.length === 1);
  const [problem] = editor.diagnostics.get(key);
  assert.equal(problem.severity, 0);
  assert.equal(problem.range.startLine, 1);
  assert.equal(problem.source, "kelorin");
  const broken = addDocument(editor, path.join(folder, "b.kn"), 'import "none.kn" as none;\n');
  editor.events.open(broken);
  const brokenKey = broken.uri.toString();
  await until("import diagnostic", () => editor.diagnostics.has(brokenKey));
  assert.equal(editor.diagnostics.get(brokenKey)[0].code, "import_resolve");

  // A request right after typing must see the new text.
  document.text = 'import "tools.kn" as tools;\nprint(tools.twice(2));\n';
  document.version = 2;
  editor.events.change({ document });
  const at = (line, character) => ({ line, character });
  const { providers } = editor;
  const hover = await providers.hover.provideHover(document, at(1, 14));
  assert.match(hover.contents.value, /fn twice\(value\)/);
  await until("cleared diagnostics", () => editor.diagnostics.get(key)?.length === 0);
  const members = await providers.completion.provideCompletionItems(document, at(1, 12));
  assert.deepEqual(members.map((item) => item.label), ["twice"]);
  const help = await providers.signature.provideSignatureHelp(document, at(1, 18));
  assert.equal(help.signatures[0].parameters[0].label, "value");
  const target = await providers.definition.provideDefinition(document, at(1, 14));
  assert(target.uri.path.endsWith("/tools.kn"));
  const symbols = await providers.symbols.provideDocumentSymbols(document);
  assert.deepEqual(symbols.map((item) => item.name), ["tools"]);
  const context = { includeDeclaration: true };
  const uses = await providers.references.provideReferences(document, at(1, 7), context);
  assert.equal(uses.length, 2);
  document.text = "fn f() {\nreturn 1;\n}\n";
  editor.events.change({ document });
  const edits = await providers.formatting.provideDocumentFormattingEdits(document, {});
  assert.equal(edits[0].newText, "fn f() {\n    return 1;\n}\n");
  assert.equal(await providers.hover.provideHover(document, at(2, 1)), undefined);

  editor.events.close(document);
  assert(!editor.diagnostics.has(key));
  await editor.commands["kelorin.restartServer"]();
  assert.equal(started(editor), 2);
  editor.settings["kelorin.lsp.enabled"] = false;
  editor.events.configuration(changed("kelorin.lsp"));
  await extension.deactivate();
  assert.equal(started(editor), 2);
  assert.equal(await providers.hover.provideHover(document, at(0, 1)), undefined);
  console.log("PASS: client features, unsaved text, restart, and disabling.");
}

async function testMissingExecutable(folder) {
  const editor = createEditor({ "kelorin.executable": path.join(folder, "missing") });
  editor.answer = "Open Settings";
  const document = addDocument(editor, path.join(folder, "a.kn"), "let a = 1;");
  const extension = activate(editor);
  const advice = () => editor.messages.filter((text) => text.includes("features are off")).length;
  await until("advice", () => editor.messages.some((text) => text.includes("kelorin.executable")));
  editor.events.open(document);
  editor.events.change({ document });
  editor.events.save(document);
  assert.equal(await editor.providers.hover.provideHover(document, { line: 0, character: 5 }), undefined);
  assert.equal(advice(), 1);

  editor.settings["kelorin.executable"] = compiler;
  editor.events.configuration(changed("kelorin.executable"));
  await until("recovery", () => editor.diagnostics.has(document.uri.toString()));
  await extension.deactivate();
  console.log("PASS: a missing program gives one hint and recovers from settings.");
}

async function testTrust(folder) {
  const marker = path.join(folder, "started");
  const script = path.join(folder, "workspace program");
  fs.writeFileSync(script, `#!/bin/sh\n: > '${marker}'\nexec '${compiler}' "$@"\n`, { mode: 0o755 });
  const editor = createEditor({ "kelorin.executable": script }, { trusted: false });
  const extension = activate(editor);
  await editor.commands["kelorin.restartServer"]();
  editor.events.configuration(changed("kelorin.executable"));
  await new Promise((resolve) => setTimeout(resolve, 300));
  assert(!fs.existsSync(marker), "a program ran in an untrusted workspace");
  editor.api.workspace.isTrusted = true;
  editor.events.trust();
  await until("start after trust", () => fs.existsSync(marker));
  await extension.deactivate();
  console.log("PASS: nothing runs before the workspace is trusted.");
}

async function testSettings() {
  const editor = createEditor({
    "kelorin.lsp.enabled": false,
    "files.associations": { "*.txt": "plain" },
  });
  const extension = activate(editor);
  await new Promise(setImmediate);
  assert.deepEqual(editor.updates, [], "settings changed without being asked");
  assert.equal(editor.messages.length, 1);
  await editor.commands["kelorin.applyFileIcons"]();
  await editor.commands["kelorin.recognizeKnFiles"]();
  assert.deepEqual(editor.updates, ["workbench.iconTheme", "files.associations"]);
  assert.deepEqual(editor.settings["files.associations"], { "*.txt": "plain", "*.kn": "kelorin" });
  const { decorations } = editor;
  assert.equal(decorations.provideFileDecoration(editor.uri("file:///a.kn")).badge, "K");
  assert.equal(decorations.provideFileDecoration(editor.uri("file:///a.txt")), undefined);
  await extension.deactivate();
  console.log("PASS: user settings change only on request.");
}

async function testCrashes(folder) {
  const script = path.join(folder, "crash");
  fs.writeFileSync(script, "#!/bin/sh\nexit 3\n", { mode: 0o755 });
  const log = [];
  const reasons = [];
  const server = new LanguageServer({
    clientVersion: "test", restartDelay: 1, log: (text) => log.push(text),
    onDiagnostics() {}, onReady() {}, onUnavailable: (reason) => reasons.push(reason),
  });
  await server.start(script);
  await until("giving up", () => reasons.length > 0);
  await new Promise((resolve) => setTimeout(resolve, 100));
  assert.deepEqual(reasons, ["the language server stopped repeatedly"]);
  assert.equal(log.filter((line) => line.startsWith("Starting")).length, 5);
  assert.equal(await server.request("anything", {}), null);
  await Promise.all([server.start(compiler), server.start(compiler), server.stop()]);
  assert.equal(server.child, undefined);
  console.log("PASS: a crashing server is restarted a few times, then left alone.");
}

async function main() {
  const folder = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "kelorin client "));
  try {
    await testFeatures(folder);
    await testMissingExecutable(folder);
    await testTrust(folder);
    await testSettings();
    await testCrashes(folder);
  } finally {
    fs.rmSync(folder, { recursive: true });
  }
}

main().then(
  () => process.exit(0),
  (error) => {
    console.error(error);
    process.exit(1);
  }
);
