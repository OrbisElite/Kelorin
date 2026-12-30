// ==========================================================================
// KELORIN / Language server features
//
// File     : tests/lsp-features.cjs
// Purpose  : Drive `kelorin lsp` as an editor would and check its answers.
// Contract : Called by tests/lsp-features.sh with the executable and an
//            empty working directory.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const { spawn } = require("child_process");
const fs = require("fs");
const path = require("path");
const { pathToFileURL } = require("url");
const { MessageReader } = require("../integrations/editors/server.js");

const [compiler, work] = process.argv.slice(2);
let passed = 0;

function check(name, condition, detail) {
  if (!condition) {
    throw new Error(`FAIL: lsp ${name}: ${JSON.stringify(detail)}`);
  }
  passed += 1;
  console.log(`PASS: lsp ${name}`);
}

/** Escape everything beyond ASCII, as some clients do. */
function encode(message) {
  const body = JSON.stringify(message).replace(
    /[\u007f-\uffff]/g,
    (unit) => `\\u${unit.charCodeAt(0).toString(16).padStart(4, "0")}`
  );
  return `Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`;
}

/** One session. Messages wait in a queue until a test asks for them. */
class Session {
  constructor() {
    this.child = spawn(compiler, ["lsp"], { stdio: ["pipe", "pipe", "ignore"] });
    this.queue = [];
    this.waiting = [];
    this.lastId = 0;
    this.diagnostics = new Map();
    const reader = new MessageReader((message) => this.deliver(message));
    this.child.stdout.on("data", (chunk) => reader.push(chunk));
    this.exited = new Promise((resolve) => this.child.on("exit", resolve));
    this.exited.then(() => this.waiting.forEach(({ reject }) => reject(new Error("server ended"))));
  }

  static async start() {
    const session = new Session();
    await session.request("initialize", { capabilities: {} });
    session.notify("initialized", {});
    return session;
  }

  deliver(message) {
    if (message.method === "textDocument/publishDiagnostics") {
      this.diagnostics.set(message.params.uri, message.params.diagnostics);
    }
    const next = this.waiting.shift();
    if (next) next.resolve(message);
    else this.queue.push(message);
  }

  receive() {
    if (this.queue.length > 0) return Promise.resolve(this.queue.shift());
    return new Promise((resolve, reject) => this.waiting.push({ resolve, reject }));
  }

  raw(data) {
    this.child.stdin.write(data);
  }

  notify(method, params) {
    this.raw(encode({ jsonrpc: "2.0", method, params }));
  }

  async request(method, params) {
    const id = ++this.lastId;
    this.raw(encode({ jsonrpc: "2.0", id, method, params }));
    for (;;) {
      const message = await this.receive();
      if (message.id === id) return message;
    }
  }

  async open(uri, text) {
    this.notify("textDocument/didOpen", {
      textDocument: { uri, languageId: "kelorin", version: 1, text },
    });
    while ((await this.receive()).params?.uri !== uri);
    return this.diagnostics.get(uri);
  }

  /** Open a source without its `|` and send a request for that place. */
  async at(method, uri, marked, extra) {
    const [before, after] = marked.split("|");
    await this.open(uri, before + after);
    const lines = before.split("\n");
    const position = { line: lines.length - 1, character: lines.at(-1).length };
    const params = { textDocument: { uri }, position, ...extra };
    return (await this.request(`textDocument/${method}`, params)).result;
  }
}

const labels = (items) => items.map((item) => item.label);
const names = (items) => items.map((item) => item.name);
const starts = (ranges) => ranges.map(({ start }) => `${start.line}:${start.character}`).join(" ");

const folder = path.join(fs.realpathSync(work), "with space é");
const uriOf = (name) => pathToFileURL(path.join(folder, name)).href;
const MAIN = uriOf("main.kn");
const MODULE = uriOf("tools.kn");
const IMPORT = 'import "tools.kn" as tools;\n';

async function testDiagnostics(session) {
  let found = await session.open(MAIN, `${IMPORT}tools.twice(1);\n`);
  check("import resolves beside the document", found.length === 0, found);
  found = await session.open(MAIN, IMPORT);
  check("warnings are not errors", found.length === 1 && found[0].severity === 2, found);
  found = await session.open(MAIN, 'let a = "é😀"; let = 2;\n');
  check("diagnostic columns are UTF-16", starts([found[0].range]) === "0:19", found);
  await session.open(MAIN, IMPORT);
  found = await session.open(MODULE, "export fn twice(value) {");
  check("unsaved module is checked", found.length === 1, found);
  session.notify("textDocument/didSave", { textDocument: { uri: MODULE } });
  await session.receive();
  await session.receive();
  found = session.diagnostics.get(MAIN);
  check(
    "module error appears at its import",
    found.length === 1 && starts([found[0].range]) === "0:7" && found[0].message.includes("tools.kn"),
    found
  );
}

async function testCompletion(session) {
  await session.open(MODULE, "// Fresh.\nexport fn unsaved(first, second) {}\n");
  let items = await session.at("completion", MAIN, `${IMPORT}tools.|`);
  check("members come from the unsaved module", labels(items).join() === "unsaved", items);
  session.notify("textDocument/didClose", { textDocument: { uri: MODULE } });
  items = await session.at("completion", MAIN, `${IMPORT}tools.|`);
  check("members come from disk after close", labels(items).join() === "twice,limit", items);
  check("private members stay hidden", !labels(items).includes("hidden"), items);

  items = await session.at("completion", MAIN, "fn add(left, right) { let sum = 1; |} fn later() {}");
  const offered = labels(items);
  const wanted = ["add", "left", "right", "sum", "later", "print", "while"];
  check("completion offers names, builtins, and keywords", wanted.every((n) => offered.includes(n)), offered);
  check("completion has no duplicates", new Set(offered).size === offered.length, offered);
  const slice = items.find((item) => item.label === "text_slice");
  check("completion shows signatures", slice.detail === "text_slice(text, start, end) -> text", slice);
  const silent = {
    comment: "// pri|",
    string: 'print("pri|',
    "new name": "let pri|",
    "number member": "let a = 1; a.|",
  };
  for (const [name, text] of Object.entries(silent)) {
    items = await session.at("completion", MAIN, text);
    check(`completion is silent in a ${name}`, items.length === 0, items);
  }
}

async function testHelp(session) {
  let result = await session.at("hover", MAIN, "pri|nt(1);");
  let text = result.contents.value;
  check("hover documents builtins", text.includes("print(value) -> unit") && text.includes("newline"), text);
  result = await session.at("hover", MAIN, `${IMPORT}tools.twi|ce(1);`);
  text = result.contents.value;
  check("hover documents members", text.includes("fn twice(value)") && text.includes("Doubles"), text);
  check("hover ignores strings", (await session.at("hover", MAIN, '"pri|nt";')) === null);

  result = await session.at("signatureHelp", MAIN, 'map_set(a, f("x", [1, 2]), |');
  check(
    "call help counts outer arguments",
    result.activeParameter === 2 && result.signatures[0].label.startsWith("map_set("),
    result
  );
  result = await session.at("signatureHelp", MAIN, "fn add(left, right) {} print(add(1, |))");
  const parameters = labels(result.signatures[0].parameters).join();
  check("call help knows local functions", parameters === "left,right", result);
  result = await session.at("signatureHelp", MAIN, "fn add(|");
  check("call help ignores definitions", result === null, result);
}

async function testNavigation(session) {
  let source = `${IMPORT}let top = 1;\nexport fn outer() {\n    let local = 1;\n    fn inner() {}\n}\n|`;
  const symbols = await session.at("documentSymbol", MAIN, source);
  check("symbols list the top level", names(symbols).join() === "tools,top,outer", symbols);
  check("symbols nest functions", names(symbols[2].children).join() === "inner", symbols);
  check("symbol covers its body", symbols[2].range.end.line === 5, symbols[2]);

  let result = await session.at("definition", MAIN, `${IMPORT}print(tools.lim|it);`);
  check("definition opens the module", result.uri === MODULE && starts([result.range]) === "2:11", result);
  source = 'let x = "😀"; { let x = 2; x; } print("😀", |x); // x "x"';
  result = await session.at("definition", MAIN, source);
  check("definition respects scope", starts([result.range]) === "0:4", result);
  const references = async (includeDeclaration) => {
    const found = await session.at("references", MAIN, source, { context: { includeDeclaration } });
    return starts(found.map((item) => item.range));
  };
  result = await references(true);
  check("references skip text and inner names", result === "0:4 0:44", result);
  result = await references(false);
  check("references can omit the declaration", result === "0:44", result);

  await session.open(MAIN, 'fn f() {\nprint("{");\n}\nlet a = "😀";  ');
  const reply = await session.request("textDocument/formatting", {
    textDocument: { uri: MAIN },
    options: {},
  });
  const [edit] = reply.result;
  const formatted = 'fn f() {\n    print("{");\n}\nlet a = "😀";\n';
  const { end } = edit.range;
  check(
    "formatting covers the whole document",
    edit.newText === formatted && end.line === 3 && end.character === 15,
    edit
  );
}

async function testDamagedInput() {
  let session = await Session.start();
  session.raw("Content-Length: 5\r\n\r\n{bad}");
  let reply = await session.receive();
  check("bad JSON is reported", reply.error.code === -32700, reply);
  session.raw("Content-Length: 4294967296000\r\n\r\n");
  session.child.stdin.end();
  check("absurd length does not allocate", (await session.exited) === 0);

  session = new Session();
  reply = await session.request("textDocument/hover", {});
  check("requests wait for initialize", reply.error.code === -32002, reply);
  await session.request("initialize", {});
  session.raw("no header here\r\n\r\n");
  reply = await session.receive();
  check("missing length is reported", reply.error.code === -32600, reply);
  session.notify("$/cancelRequest", { id: 1 });
  reply = await session.request("textDocument/unknown", {});
  check("cancelling is not answered", reply.error.code === -32601, reply);

  const frame = encode({ jsonrpc: "2.0", id: "part", method: "nothing" });
  for (let at = 0; at < frame.length; at += 7) {
    session.raw(frame.slice(at, at + 7));
    await new Promise(setImmediate);
  }
  reply = await session.receive();
  check("partial writes are joined", reply.id === "part", reply);

  let found = await session.open(MAIN, `// ${"x".repeat(5 * 1024 * 1024)}`);
  check("oversized source is a diagnostic", found[0].message.includes("4 MiB"), found);
  found = await session.open("untitled:one", "let a = 1;");
  check("untitled document is checked", found.length === 0, found);
  reply = await session.request("textDocument/hover", { textDocument: { uri: "file:///none.kn" } });
  check("unknown document is empty", reply.result === null, reply);
  reply = await session.request("textDocument/hover");
  check("missing parameters are empty", reply.result === null, reply);
  return session;
}

async function testEnding(session) {
  await session.request("shutdown", null);
  const reply = await session.request("textDocument/hover", {});
  check("requests stop after shutdown", reply.error.code === -32600, reply);
  session.notify("exit", null);
  check("orderly exit succeeds", (await session.exited) === 0);
  const abrupt = await Session.start();
  abrupt.notify("exit", null);
  check("exit without shutdown fails", (await abrupt.exited) !== 0);
}

async function main() {
  fs.mkdirSync(folder);
  fs.writeFileSync(
    path.join(folder, "tools.kn"),
    "// Doubles a number.\nexport fn twice(value) { return value * 2; }\n" +
      "export let limit = 9;\nfn hidden() {}\n"
  );
  const session = await Session.start();
  await testDiagnostics(session);
  await testCompletion(session);
  await testHelp(session);
  await testNavigation(session);
  session.child.stdin.end();
  check("closed input ends the session", (await session.exited) === 0);
  await testEnding(await testDamagedInput());
  console.log(`Language server acceptance passed (${passed} checks).`);
}

// A lost answer must fail the suite instead of blocking it.
const limit = setTimeout(() => {
  console.error("FAIL: lsp did not answer in time");
  process.exit(1);
}, 60000);

main().then(
  () => clearTimeout(limit),
  (error) => {
    console.error(error.message);
    process.exit(1);
  }
);
