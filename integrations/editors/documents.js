// ==========================================================================
// KELORIN / Open documents
//
// File     : integrations/editors/documents.js
// Purpose  : Keep the language server's copy of each document current.
// Contract : Sends whole documents. Typing is grouped, and a request always
//            sees the latest text.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const TYPING_PAUSE = 150;
// The server reads imports from disk, so other schemes have nothing to offer.
const SCHEMES = ["file", "untitled"];

const SELECTOR = SCHEMES.map((scheme) => ({ language: "kelorin", scheme }));

class Documents {
  constructor(server) {
    this.server = server;
    /** Timers of edited documents that the server has not seen yet. */
    this.waiting = new Map();
    this.opened = new Set();
  }

  accepts(document) {
    return document.languageId === "kelorin" && SCHEMES.includes(document.uri.scheme);
  }

  /** A new server knows no documents. */
  reset() {
    for (const timer of this.waiting.values()) {
      clearTimeout(timer);
    }
    this.waiting.clear();
    this.opened.clear();
  }

  open(document) {
    const uri = document.uri.toString();
    if (!this.server.ready || !this.accepts(document) || this.opened.has(uri)) {
      return;
    }
    this.opened.add(uri);
    this.server.notify("textDocument/didOpen", {
      textDocument: {
        uri,
        languageId: "kelorin",
        version: document.version,
        text: document.getText(),
      },
    });
  }

  change(document) {
    const uri = document.uri.toString();
    if (this.opened.has(uri)) {
      clearTimeout(this.waiting.get(uri));
      this.waiting.set(uri, setTimeout(() => this.flush(document), TYPING_PAUSE));
    }
  }

  flush(document) {
    const uri = document.uri.toString();
    if (!this.waiting.has(uri)) {
      return;
    }
    clearTimeout(this.waiting.get(uri));
    this.waiting.delete(uri);
    this.server.notify("textDocument/didChange", {
      textDocument: { uri, version: document.version },
      contentChanges: [{ text: document.getText() }],
    });
  }

  save(document) {
    const uri = document.uri.toString();
    if (this.opened.has(uri)) {
      this.flush(document);
      this.server.notify("textDocument/didSave", { textDocument: { uri } });
    }
  }

  close(document) {
    const uri = document.uri.toString();
    clearTimeout(this.waiting.get(uri));
    this.waiting.delete(uri);
    if (this.opened.delete(uri)) {
      this.server.notify("textDocument/didClose", { textDocument: { uri } });
    }
  }
}

module.exports = { Documents, SELECTOR };
