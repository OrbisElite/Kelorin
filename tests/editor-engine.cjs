// ==========================================================================
// KELORIN / Grammar engine for tests
//
// File     : tests/editor-engine.cjs
// Purpose  : Apply a TextMate grammar to source without any dependency.
// Contract : Supports what the Kelorin grammar uses: match, begin/end,
//            captures, and repository includes. Anything else is an error, so
//            the grammar cannot outgrow its tests unnoticed.
//
// © Orbis Elite, Inc.
// ==========================================================================
"use strict";

const KNOWN = new Set([
  "name", "match", "begin", "end", "captures", "beginCaptures", "endCaptures",
  "patterns", "include",
]);

class Engine {
  constructor(grammar) {
    this.grammar = grammar;
    this.compiled = new Map();
    this.root = { rule: { patterns: grammar.patterns }, scopes: [grammar.scopeName] };
  }

  regex(source) {
    if (!this.compiled.has(source)) {
      this.compiled.set(source, new RegExp(source, "gd"));
    }
    return this.compiled.get(source);
  }

  /** Replace includes and plain groups by the rules they stand for. */
  expand(patterns) {
    return patterns.flatMap((rule) => {
      for (const key of Object.keys(rule)) {
        if (!KNOWN.has(key)) throw new Error(`Unsupported grammar key: ${key}`);
      }
      if (rule.include) {
        const target = this.grammar.repository[rule.include.slice(1)];
        if (!target) throw new Error(`Unknown include: ${rule.include}`);
        return this.expand([target]);
      }
      return rule.match || rule.begin ? [rule] : this.expand(rule.patterns);
    });
  }

  /** The earliest match wins; at the same place the first rule wins. */
  next(line, at, frame) {
    let best;
    const consider = (source, rule, kind) => {
      const regex = this.regex(source);
      regex.lastIndex = at;
      const found = regex.exec(line);
      if (found && (!best || found.index < best.found.index)) {
        best = { found, rule, kind };
      }
    };
    if (frame.rule.end) consider(frame.rule.end, frame.rule, "end");
    for (const rule of this.expand(frame.rule.patterns || [])) {
      consider(rule.match || rule.begin, rule, rule.match ? "match" : "begin");
    }
    return best;
  }

  /** Scopes of each character of one line, continuing from open rules. */
  line(line, stack) {
    const scopes = new Array(line.length);
    const paint = (from, to, value) => scopes.fill(value, from, to);
    const capture = (found, captures) => {
      for (const [group, { name }] of Object.entries(captures || {})) {
        const range = found.indices[group];
        if (range) {
          for (let i = range[0]; i < range[1]; i += 1) scopes[i] = [...scopes[i], name];
        }
      }
    };
    let at = 0;
    while (at <= line.length) {
      const frame = stack[stack.length - 1];
      const step = this.next(line, at, frame);
      if (!step) break;
      const { found, rule, kind } = step;
      const end = found.index + found[0].length;
      paint(at, found.index, frame.scopes);
      if (kind === "end") {
        paint(found.index, end, frame.scopes);
        capture(found, rule.endCaptures);
        stack.pop();
      } else {
        const inner = rule.name ? [...frame.scopes, rule.name] : frame.scopes;
        paint(found.index, end, inner);
        capture(found, kind === "match" ? rule.captures : rule.beginCaptures);
        if (kind === "begin") stack.push({ rule, scopes: inner });
        else if (end === at) throw new Error("A rule matched nothing.");
      }
      at = end;
    }
    paint(at, line.length, stack[stack.length - 1].scopes);
    return scopes;
  }

  /** Runs of equal scopes for every line of a source text. */
  tokenize(source) {
    const stack = [this.root];
    return source.split("\n").map((line) => {
      const scopes = this.line(line, stack);
      const tokens = [];
      scopes.forEach((value, i) => {
        const last = tokens[tokens.length - 1];
        if (last && last.scopes.join(" ") === value.join(" ")) last.text += line[i];
        else tokens.push({ start: i, text: line[i], scopes: value });
      });
      return tokens;
    });
  }
}

module.exports = { Engine };
