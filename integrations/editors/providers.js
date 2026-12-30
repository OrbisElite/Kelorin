// ==========================================================================
// KELORIN / Editor features
//
// File     : integrations/editors/providers.js
// Purpose  : Offer the answers of the language server to the editor.
// Contract : Converts between protocol data and editor objects, nothing more.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const vscode = require("vscode");
const { SELECTOR } = require("./documents.js");

function toRange(range) {
  return new vscode.Range(
    range.start.line,
    range.start.character,
    range.end.line,
    range.end.character
  );
}

function toLocation(location) {
  return new vscode.Location(vscode.Uri.parse(location.uri), toRange(location.range));
}

function toMarkdown(content) {
  return content && new vscode.MarkdownString(content.value);
}

function toDiagnostic(item) {
  // Severities start at one in the protocol and at zero in the editor.
  const severity = (item.severity || 1) - 1;
  const result = new vscode.Diagnostic(toRange(item.range), item.message, severity);
  result.source = item.source;
  result.code = item.code;
  return result;
}

function toCompletion(item) {
  // Completion kinds are numbered the same way, one apart.
  const result = new vscode.CompletionItem(item.label, item.kind - 1);
  result.detail = item.detail;
  result.documentation = toMarkdown(item.documentation);
  return result;
}

function toSymbol(item) {
  const result = new vscode.DocumentSymbol(
    item.name,
    item.detail || "",
    item.kind - 1,
    toRange(item.range),
    toRange(item.selectionRange)
  );
  result.children = (item.children || []).map(toSymbol);
  return result;
}

function toSignatureHelp(help) {
  const result = new vscode.SignatureHelp();
  result.activeSignature = help.activeSignature;
  result.activeParameter = help.activeParameter;
  result.signatures = help.signatures.map((item) => {
    const signature = new vscode.SignatureInformation(
      item.label,
      toMarkdown(item.documentation)
    );
    signature.parameters = item.parameters.map(
      (parameter) => new vscode.ParameterInformation(parameter.label)
    );
    return signature;
  });
  return result;
}

/** Register every feature. Without a server each one has nothing to offer. */
function registerProviders(server, documents) {
  const ask = async (method, document, position, convert, extra) => {
    documents.flush(document);
    const result = await server.request(`textDocument/${method}`, {
      textDocument: { uri: document.uri.toString() },
      ...(position && { position: { line: position.line, character: position.character } }),
      ...extra,
    });
    return result ? convert(result) : undefined;
  };
  const each = (convert) => (items) => items.map(convert);
  const { languages } = vscode;
  return [
    languages.registerCompletionItemProvider(
      SELECTOR,
      {
        provideCompletionItems: (document, position) =>
          ask("completion", document, position, each(toCompletion)),
      },
      "."
    ),
    languages.registerHoverProvider(SELECTOR, {
      provideHover: (document, position) =>
        ask(
          "hover",
          document,
          position,
          (hover) => new vscode.Hover(toMarkdown(hover.contents), toRange(hover.range))
        ),
    }),
    languages.registerSignatureHelpProvider(
      SELECTOR,
      {
        provideSignatureHelp: (document, position) =>
          ask("signatureHelp", document, position, toSignatureHelp),
      },
      "(",
      ","
    ),
    languages.registerDocumentSymbolProvider(SELECTOR, {
      provideDocumentSymbols: (document) =>
        ask("documentSymbol", document, undefined, each(toSymbol)),
    }),
    languages.registerDefinitionProvider(SELECTOR, {
      provideDefinition: (document, position) =>
        ask("definition", document, position, toLocation),
    }),
    languages.registerReferenceProvider(SELECTOR, {
      provideReferences: (document, position, context) =>
        ask("references", document, position, each(toLocation), { context }),
    }),
    languages.registerDocumentFormattingEditProvider(SELECTOR, {
      provideDocumentFormattingEdits: (document, options) =>
        ask(
          "formatting",
          document,
          undefined,
          each((edit) => vscode.TextEdit.replace(toRange(edit.range), edit.newText)),
          { options }
        ),
    }),
  ];
}

module.exports = { registerProviders, toDiagnostic };
