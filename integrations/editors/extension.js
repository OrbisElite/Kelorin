// © Orbis Elite, Inc.
// Minimal Kelorin language services: spawn `kelorin lsp` when available.
"use strict";

const vscode = require("vscode");
const { spawn } = require("child_process");

/** @type {import("child_process").ChildProcessWithoutNullStreams | undefined} */
let server;
/** @type {vscode.DiagnosticCollection | undefined} */
let diagnostics;
let nextId = 1;
/** @type {Map<number, (value: any) => void>} */
const pending = new Map();
let buffer = Buffer.alloc(0);

function executable() {
  return vscode.workspace.getConfiguration("kelorin").get("executable", "kelorin") || "kelorin";
}

function preferredIconTheme() {
  return vscode.workspace.getConfiguration("kelorin").get("iconTheme", "kelorin") || "kelorin";
}

function send(message) {
  if (!server || !server.stdin.writable) {
    return;
  }
  const body = JSON.stringify(message);
  server.stdin.write(`Content-Length: ${Buffer.byteLength(body, "utf8")}\r\n\r\n${body}`);
}

function request(method, params) {
  const id = nextId++;
  return new Promise((resolve) => {
    pending.set(id, resolve);
    send({ jsonrpc: "2.0", id, method, params });
  });
}

function notify(method, params) {
  send({ jsonrpc: "2.0", method, params });
}

function handleBody(text) {
  let message;
  try {
    message = JSON.parse(text);
  } catch {
    return;
  }
  if (message.id != null && pending.has(message.id)) {
    const resolve = pending.get(message.id);
    pending.delete(message.id);
    resolve(message);
    return;
  }
  if (message.method === "textDocument/publishDiagnostics" && diagnostics) {
    const uri = vscode.Uri.parse(message.params.uri);
    const items = (message.params.diagnostics || []).map((item) => {
      const range = new vscode.Range(
        item.range.start.line,
        item.range.start.character,
        item.range.end.line,
        item.range.end.character
      );
      return new vscode.Diagnostic(range, item.message, vscode.DiagnosticSeverity.Error);
    });
    diagnostics.set(uri, items);
  }
}

function onData(chunk) {
  buffer = Buffer.concat([buffer, chunk]);
  while (true) {
    const headerEnd = buffer.indexOf("\r\n\r\n");
    if (headerEnd < 0) {
      return;
    }
    const header = buffer.slice(0, headerEnd).toString("utf8");
    const match = /Content-Length:\s*(\d+)/i.exec(header);
    if (!match) {
      buffer = buffer.slice(headerEnd + 4);
      continue;
    }
    const length = Number(match[1]);
    const start = headerEnd + 4;
    if (buffer.length < start + length) {
      return;
    }
    const body = buffer.slice(start, start + length).toString("utf8");
    buffer = buffer.slice(start + length);
    handleBody(body);
  }
}

async function startServer() {
  const enabled = vscode.workspace.getConfiguration("kelorin").get("lsp.enabled", true);
  if (!enabled) {
    return;
  }
  const command = executable();
  try {
    server = spawn(command, ["lsp"], { stdio: ["pipe", "pipe", "pipe"] });
  } catch (error) {
    vscode.window.showWarningMessage(`Kelorin LSP could not start (${command}): ${error}`);
    return;
  }
  server.stdout.on("data", onData);
  server.stderr.on("data", () => {});
  server.on("exit", () => {
    server = undefined;
  });
  await request("initialize", {
    processId: process.pid,
    capabilities: {},
    clientInfo: { name: "kelorin-language", version: "0.6.7" },
  });
  notify("initialized", {});
}

function openDocument(document) {
  if (document.languageId !== "kelorin" || !server) {
    return;
  }
  notify("textDocument/didOpen", {
    textDocument: {
      uri: document.uri.toString(),
      languageId: "kelorin",
      version: document.version,
      text: document.getText(),
    },
  });
}

function changeDocument(document) {
  if (document.languageId !== "kelorin" || !server) {
    return;
  }
  notify("textDocument/didChange", {
    textDocument: {
      uri: document.uri.toString(),
      version: document.version,
    },
    contentChanges: [{ text: document.getText() }],
  });
}

async function applyFileIcons() {
  const themeId = preferredIconTheme();
  const config = vscode.workspace.getConfiguration();
  await config.update("workbench.iconTheme", themeId, vscode.ConfigurationTarget.Global);
  await config.update("explorer.decorations.badges", true, vscode.ConfigurationTarget.Global);
  await config.update("explorer.decorations.colors", true, vscode.ConfigurationTarget.Global);
  const active = vscode.workspace.getConfiguration().get("workbench.iconTheme");
  if (active !== themeId) {
    console.warn(`Kelorin icon theme '${themeId}' did not stick (active=${active})`);
    vscode.window.showWarningMessage(
      `Kelorin icon theme '${themeId}' was requested but the editor kept '${active || "none"}'. Open File Icon Theme and choose Kelorin.`
    );
    return false;
  }
  return true;
}

async function recognizeKnFiles() {
  const config = vscode.workspace.getConfiguration();
  const associations = Object.assign({}, config.get("files.associations") || {});
  associations["*.kn"] = "kelorin";
  await config.update("files.associations", associations, vscode.ConfigurationTarget.Global);
  for (const document of vscode.workspace.textDocuments) {
    if (document.uri.fsPath.toLowerCase().endsWith(".kn") && document.languageId !== "kelorin") {
      await vscode.languages.setTextDocumentLanguage(document, "kelorin");
    }
  }
}

async function ensureKelorinRecognition() {
  await recognizeKnFiles();
  await applyFileIcons();
}

function registerFileDecorations(context) {
  const orange = new vscode.ThemeColor("charts.orange");
  const provider = {
    onDidChangeFileDecorations: undefined,
    provideFileDecoration(uri) {
      if (!uri.path.toLowerCase().endsWith(".kn")) {
        return undefined;
      }
      return {
        badge: "K",
        tooltip: "Kelorin",
        color: orange,
        propagate: false,
      };
    },
  };
  context.subscriptions.push(vscode.window.registerFileDecorationProvider(provider));
}

/**
 * @param {vscode.ExtensionContext} context
 */
async function activate(context) {
  diagnostics = vscode.languages.createDiagnosticCollection("kelorin");
  context.subscriptions.push(diagnostics);
  registerFileDecorations(context);
  context.subscriptions.push(
    vscode.commands.registerCommand("kelorin.applyFileIcons", async () => {
      const ok = await applyFileIcons();
      if (ok) {
        vscode.window.showInformationMessage("Kelorin file icons applied.");
      }
    }),
    vscode.commands.registerCommand("kelorin.recognizeKnFiles", async () => {
      await recognizeKnFiles();
      vscode.window.showInformationMessage("Kelorin now recognizes *.kn files.");
    })
  );
  try {
    await ensureKelorinRecognition();
  } catch (error) {
    console.warn("Kelorin recognition setup failed", error);
  }
  await startServer();
  for (const document of vscode.workspace.textDocuments) {
    openDocument(document);
  }
  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument(openDocument),
    vscode.workspace.onDidChangeTextDocument((event) => changeDocument(event.document)),
    vscode.workspace.onDidCloseTextDocument((document) => {
      if (diagnostics) {
        diagnostics.delete(document.uri);
      }
      if (server) {
        notify("textDocument/didClose", {
          textDocument: { uri: document.uri.toString() },
        });
      }
    })
  );
}

function deactivate() {
  if (server) {
    request("shutdown", null).finally(() => {
      notify("exit", null);
      if (server) {
        server.kill();
      }
    });
  }
}

module.exports = { activate, deactivate };
