// ==========================================================================
// KELORIN / Editor extension
//
// File     : integrations/editors/extension.js
// Purpose  : Connect the editor to the Kelorin language server and icons.
// Contract : Starts a program only in a trusted workspace and changes user
//            settings only when the user asks for it.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const os = require("os");
const path = require("path");
const vscode = require("vscode");
const { Documents } = require("./documents.js");
const { registerProviders, toDiagnostic } = require("./providers.js");
const { LanguageServer } = require("./server.js");

const ICON_QUESTION = "kelorin.askedAboutIcons";

/** @type {LanguageServer | undefined} */
let server;

function setting(name, fallback) {
  return vscode.workspace.getConfiguration("kelorin").get(name, fallback);
}

/** A bare name is found on PATH; anything else becomes an absolute path. */
function executable() {
  const value = String(setting("executable", "kelorin")).trim() || "kelorin";
  if (value.startsWith("~/")) {
    return path.join(os.homedir(), value.slice(2));
  }
  if (!/[\\/]/.test(value) || path.isAbsolute(value)) {
    return value;
  }
  const folder = vscode.workspace.workspaceFolders?.[0]?.uri;
  return folder?.scheme === "file" ? path.resolve(folder.fsPath, value) : value;
}

async function offerSettings(reason) {
  const choice = await vscode.window.showWarningMessage(
    `Kelorin language features are off: ${reason}. ` +
      "Highlighting still works. Set the path of the kelorin program to enable them.",
    "Open Settings"
  );
  if (choice) {
    await vscode.commands.executeCommand(
      "workbench.action.openSettings",
      "kelorin.executable"
    );
  }
}

/** Start, restart, or stop the server so that it matches the settings. */
async function updateServer() {
  // The executable can come from workspace settings, and the server reads
  // workspace files. Neither may happen before the user trusts the workspace.
  if (vscode.workspace.isTrusted && setting("lsp.enabled", true)) {
    await server.start(executable());
  } else {
    await server.stop();
  }
}

function connectServer(context) {
  const log = vscode.window.createOutputChannel("Kelorin");
  const diagnostics = vscode.languages.createDiagnosticCollection("kelorin");
  let warned = false;
  server = new LanguageServer({
    clientVersion: context.extension.packageJSON.version,
    log: (text) => log.appendLine(text),
    onDiagnostics: ({ uri, diagnostics: items }) =>
      diagnostics.set(vscode.Uri.parse(uri), items.map(toDiagnostic)),
    onReady: () => {
      documents.reset();
      vscode.workspace.textDocuments.forEach((document) => documents.open(document));
    },
    onUnavailable: (reason) => {
      log.appendLine(`Language server unavailable: ${reason}`);
      diagnostics.clear();
      if (!warned) {
        warned = true;
        offerSettings(reason);
      }
    },
  });
  const documents = new Documents(server);
  const { workspace } = vscode;
  context.subscriptions.push(
    log,
    diagnostics,
    ...registerProviders(server, documents),
    workspace.onDidOpenTextDocument((document) => documents.open(document)),
    workspace.onDidChangeTextDocument((event) => documents.change(event.document)),
    workspace.onDidSaveTextDocument((document) => documents.save(document)),
    workspace.onDidCloseTextDocument((document) => {
      documents.close(document);
      diagnostics.delete(document.uri);
    }),
    workspace.onDidGrantWorkspaceTrust(updateServer),
    workspace.onDidChangeConfiguration((event) => {
      if (["kelorin.executable", "kelorin.lsp"].some((key) => event.affectsConfiguration(key))) {
        warned = false;
        diagnostics.clear();
        updateServer();
      }
    }),
    vscode.commands.registerCommand("kelorin.restartServer", () => {
      warned = false;
      return updateServer();
    })
  );
}

async function applyFileIcons() {
  const theme = setting("iconTheme", "kelorin");
  const config = vscode.workspace.getConfiguration("workbench");
  await config.update("iconTheme", theme, vscode.ConfigurationTarget.Global);
  const active = vscode.workspace.getConfiguration("workbench").get("iconTheme");
  if (active === theme) {
    vscode.window.showInformationMessage("Kelorin file icons applied.");
  } else {
    // A workspace setting can override the user setting that was just written.
    vscode.window.showWarningMessage(
      `This workspace keeps the file icon theme "${active}". Choose Kelorin under File Icon Theme.`
    );
  }
}

/** Associate `.kn` with Kelorin for users whose settings say otherwise. */
async function recognizeFiles() {
  const config = vscode.workspace.getConfiguration("files");
  const associations = { ...config.get("associations"), "*.kn": "kelorin" };
  await config.update("associations", associations, vscode.ConfigurationTarget.Global);
  for (const document of vscode.workspace.textDocuments) {
    if (document.uri.path.endsWith(".kn") && document.languageId !== "kelorin") {
      await vscode.languages.setTextDocumentLanguage(document, "kelorin");
    }
  }
  vscode.window.showInformationMessage("Kelorin now recognizes *.kn files.");
}

/** Offer the icon theme once. Changing it unasked would replace the user's. */
async function offerIcons(context) {
  const current = vscode.workspace.getConfiguration("workbench").get("iconTheme");
  if (context.globalState.get(ICON_QUESTION) || String(current).startsWith("kelorin")) {
    return;
  }
  await context.globalState.update(ICON_QUESTION, true);
  const choice = await vscode.window.showInformationMessage(
    "Use the Kelorin file icon theme? It replaces your current file icons.",
    "Use Icons",
    "Not Now"
  );
  if (choice === "Use Icons") {
    await applyFileIcons();
  }
}

function markFiles() {
  const color = new vscode.ThemeColor("charts.orange");
  return vscode.window.registerFileDecorationProvider({
    provideFileDecoration: (uri) =>
      uri.path.endsWith(".kn") ? { badge: "K", tooltip: "Kelorin", color } : undefined,
  });
}

/** @param {vscode.ExtensionContext} context */
function activate(context) {
  context.subscriptions.push(
    markFiles(),
    vscode.commands.registerCommand("kelorin.applyFileIcons", applyFileIcons),
    vscode.commands.registerCommand("kelorin.recognizeKnFiles", recognizeFiles)
  );
  connectServer(context);
  // Neither may delay activation: one waits for a process, one for the user.
  updateServer();
  offerIcons(context);
}

function deactivate() {
  return server?.stop();
}

module.exports = { activate, deactivate };
