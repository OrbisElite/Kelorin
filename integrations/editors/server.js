// ==========================================================================
// KELORIN / Language server connection
//
// File     : integrations/editors/server.js
// Purpose  : Run `kelorin lsp`, exchange messages with it, and restart it.
// Contract : Independent of the editor API. A missing or failing server never
//            throws into the editor; requests then resolve to null.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const { spawn } = require("child_process");

const SEPARATOR = "\r\n\r\n";
const START_TIMEOUT = 10000;
const STOP_TIMEOUT = 2000;
// A server that keeps failing is left stopped instead of restarted forever.
const RESTART_LIMIT = 4;
const RESTART_WINDOW = 180000;

/** Split a byte stream into message bodies. */
class MessageReader {
  constructor(onMessage) {
    this.onMessage = onMessage;
    this.buffer = Buffer.alloc(0);
  }

  push(chunk) {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    for (;;) {
      const end = this.buffer.indexOf(SEPARATOR);
      if (end < 0) {
        return;
      }
      const start = end + SEPARATOR.length;
      const header = this.buffer.toString("latin1", 0, end);
      const length = Number(/content-length:\s*(\d+)/i.exec(header)?.[1] ?? 0);
      if (this.buffer.length < start + length) {
        return;
      }
      const body = this.buffer.toString("utf8", start, start + length);
      this.buffer = this.buffer.subarray(start + length);
      this.deliver(body);
    }
  }

  deliver(body) {
    let message;
    try {
      message = JSON.parse(body);
    } catch {
      return;
    }
    this.onMessage(message);
  }
}

class LanguageServer {
  /**
   * @param {{
   *   clientVersion: string,
   *   log: (text: string) => void,
   *   onDiagnostics: (params: any) => void,
   *   onReady: () => void,
   *   onUnavailable: (reason: string) => void,
   *   restartDelay?: number,
   * }} options
   */
  constructor(options) {
    this.options = options;
    this.pending = new Map();
    this.nextId = 1;
    this.failures = [];
    this.child = undefined;
    this.ready = false;
    this.restartTimer = undefined;
    this.lastChange = Promise.resolve();
  }

  /** Start a server, replacing the current one. */
  start(command) {
    return this.enqueue(async () => {
      await this.shutdown();
      this.failures = [];
      this.launch(command);
    });
  }

  stop() {
    return this.enqueue(() => this.shutdown());
  }

  /** Settings can change while a server is still stopping, so take turns. */
  enqueue(change) {
    this.lastChange = this.lastChange.then(change);
    return this.lastChange;
  }

  launch(command) {
    this.options.log(`Starting ${command} lsp`);
    let child;
    try {
      child = spawn(command, ["lsp"], { stdio: "pipe", windowsHide: true });
    } catch (error) {
      this.options.onUnavailable(String(error.message || error));
      return;
    }
    this.child = child;
    const reader = new MessageReader((message) => this.receive(message));
    child.stdout.on("data", (chunk) => reader.push(chunk));
    child.stderr.on("data", (chunk) => this.options.log(String(chunk).trimEnd()));
    // Writing to a process that just ended must not reach the editor.
    child.stdin.on("error", () => {});
    child.on("error", (error) => this.ended(child, command, error));
    child.on("exit", () => this.ended(child, command));
    this.initialize(child);
  }

  async initialize(child) {
    const timer = setTimeout(() => {
      this.options.log("The language server did not answer in time.");
      child.kill();
    }, START_TIMEOUT);
    const result = await this.request("initialize", {
      processId: process.pid,
      rootUri: null,
      capabilities: {},
      clientInfo: { name: "kelorin-language", version: this.options.clientVersion },
    });
    clearTimeout(timer);
    if (result && this.child === child) {
      this.ready = true;
      this.notify("initialized", {});
      this.options.onReady();
    }
  }

  /** React once to a server that ended without being asked to. */
  ended(child, command, error) {
    if (this.child !== child) {
      return;
    }
    this.forget();
    if (error) {
      this.options.onUnavailable(error.message);
      return;
    }
    const now = Date.now();
    this.failures = this.failures.filter((time) => now - time < RESTART_WINDOW);
    this.failures.push(now);
    if (this.failures.length > RESTART_LIMIT) {
      this.options.onUnavailable("the language server stopped repeatedly");
      return;
    }
    const delay = (this.options.restartDelay ?? 1000) * 2 ** (this.failures.length - 1);
    this.options.log(`The language server stopped. Restarting in ${delay} ms.`);
    this.restartTimer = setTimeout(() => this.launch(command), delay);
  }

  forget() {
    this.child = undefined;
    this.ready = false;
    for (const resolve of this.pending.values()) {
      resolve(null);
    }
    this.pending.clear();
  }

  async shutdown() {
    clearTimeout(this.restartTimer);
    const child = this.child;
    if (!child) {
      return;
    }
    const exited = new Promise((resolve) => child.once("close", resolve));
    const timer = setTimeout(() => child.kill(), STOP_TIMEOUT);
    this.request("shutdown", null);
    this.notify("exit", null);
    // From here on the end of this process is expected.
    this.child = undefined;
    this.ready = false;
    await exited;
    clearTimeout(timer);
    this.forget();
  }

  receive(message) {
    const resolve = this.pending.get(message.id);
    if (resolve) {
      this.pending.delete(message.id);
      if (message.error) {
        this.options.log(`Request failed: ${message.error.message}`);
      }
      resolve(message.result ?? null);
    } else if (message.method === "textDocument/publishDiagnostics") {
      this.options.onDiagnostics(message.params);
    }
  }

  request(method, params) {
    if (!this.child) {
      return Promise.resolve(null);
    }
    const id = this.nextId++;
    return new Promise((resolve) => {
      this.pending.set(id, resolve);
      this.send({ jsonrpc: "2.0", id, method, params });
    });
  }

  notify(method, params) {
    this.send({ jsonrpc: "2.0", method, params });
  }

  send(message) {
    if (this.child?.stdin.writable) {
      const body = JSON.stringify(message);
      const length = Buffer.byteLength(body, "utf8");
      this.child.stdin.write(`Content-Length: ${length}${SEPARATOR}${body}`);
    }
  }
}

module.exports = { LanguageServer, MessageReader };
