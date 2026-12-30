#!/bin/sh
# ==========================================================================
# KELORIN / Native allocation fuzz generator
#
# File     : tests/native-fuzz.sh
# Purpose  : Print one valid allocation-heavy program for a numeric seed.
# Contract : Programs terminate, stay small, and print the same text everywhere.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
python3 - "$1" <<'GENERATOR'
import random
import sys

# `show` prints a bounded view of any value, so shared and cyclic data is safe.
PRELUDE = """
let shared = [];
let table = map();
var latest = "none";
fn clip(t) { if (length(t) > 48) { return text_slice(t, 3, 40); } return t; }
fn show(v, depth) {
    let kind = type_of(v);
    if (kind == "integer" || kind == "float" || kind == "boolean" || kind == "text") { return clip(to_text(v)); }
    if (kind == "bytes") { return "b" + to_text(length(v)); }
    if (kind == "result") {
        if (result_is_ok(v)) { return "ok:" + show(result_value(v), depth); }
        return result_code(v) + ":" + result_message(v);
    }
    if (kind == "list") {
        if (depth == 0) { return "l" + to_text(length(v)); }
        let parts = [];
        var i = 0;
        while (i < length(v) && i < 6) { list_append(parts, show(v[i], depth - 1)); i = i + 1; }
        return "[" + text_join(parts, ",") + "]";
    }
    if (kind == "map") {
        if (depth == 0) { return "m" + to_text(length(v)); }
        let keys = map_keys(v);
        let parts = [];
        var i = 0;
        while (i < length(keys) && i < 6) { list_append(parts, keys[i] + "=" + show(v[keys[i]], depth - 1)); i = i + 1; }
        return "{" + text_join(parts, ",") + "}";
    }
    return kind;
}
fn nest(value, depth) { if (depth <= 0) { return [value]; } return [nest(value, depth - 1), "d" + to_text(depth)]; }
fn first(value) { if (type_of(value) == "list" && length(value) > 0) { return value[0]; } return value; }
fn apply(action, value) { return action(value); }
fn trim(items) { while (length(items) > 24) { list_pop(items); } return length(items); }
fn prune(items) {
    let keys = map_keys(items);
    var i = 0;
    while (i < length(keys)) { if (i % 3 != 1) { map_remove(items, keys[i]); } i = i + 1; }
    return length(items);
}
"""
WORDS = ['"a"', '"kelorin"', '"é日本"', '""', '"x\\ny"', '"0123456789abcdef"', '"key"']


class Generator:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.serial = 0
        self.functions = 0

    def pick(self, *choices):
        return self.random.choice(choices)

    def integer(self, depth=0):
        if depth > 2:
            return self.pick("n", "step", str(self.random.randint(0, 40)))
        return self.pick(
            "n", "step", str(self.random.randint(0, 99)),
            "length(%s)" % self.pick("t", "u", "xs", "ys", "m", "shared", "table"),
            "((%s %s %s) %% 1000)" % (self.integer(depth + 1), self.pick("+", "-", "*"), self.integer(depth + 1)),
            "result_value(to_integer(to_text(%s)))" % self.integer(depth + 1),
            "float_truncate(float(%s) * 1.5)" % self.integer(depth + 1),
        )

    def text(self, depth=0):
        if depth > 2:
            return self.pick("t", "u", self.random.choice(WORDS))
        inner = lambda: self.text(depth + 1)
        return self.pick(
            "t", "u", "latest", self.random.choice(WORDS),
            "to_text(%s)" % self.integer(depth + 1),
            "to_text(float(%s) / 7.0)" % self.integer(depth + 1),
            "(%s + %s)" % (inner(), inner()),
            "clip(%s + %s)" % (inner(), inner()),
            "text_slice(%s + \"xy\", 1, 2)" % inner(),
            "(%s + \"z\")[0]" % inner(),
            "text_join([%s, %s, %s], %s)" % (inner(), inner(), inner(), inner()),
            "result_value(bytes_to_text(bytes_from_text(%s)))" % inner(),
            "type_of(%s)" % self.value(depth + 1),
            "show(%s, 1)" % self.value(depth + 1),
        )

    def items(self, depth=0):
        if depth > 2:
            return self.pick("xs", "ys", "shared", "[]")
        return self.pick(
            "xs", "ys",
            "[%s]" % ", ".join(self.value(depth + 1) for _ in range(self.random.randint(0, 4))),
            "map_keys(%s)" % self.pick("m", "table"),
            "bytes_to_list(bytes_slice(bytes_from_text(%s + \"abc\"), 0, 3))" % self.text(depth + 1),
            "nest(%s, %d)" % (self.value(depth + 1), self.random.randint(0, 9)),
        )

    def mapping(self, depth=0):
        if depth > 2:
            return self.pick("m", "table")
        pairs = ", ".join("%s: %s" % (self.text(depth + 1), self.value(depth + 1)) for _ in range(self.random.randint(0, 3)))
        return self.pick("m", "map()", "{%s}" % pairs)

    def value(self, depth=0):
        action = "helper%d" % self.random.randrange(self.functions) if self.functions else "first"
        return self.pick(
            self.integer(depth), self.text(depth), self.items(depth), self.mapping(depth),
            "result_ok(%s)" % (self.value(depth + 1) if depth < 3 else "t"),
            "result_error(\"code\" + to_text(n), %s)" % self.text(depth + 1),
            "to_float(%s)" % self.text(depth + 1),
            "bytes_from_text(%s)" % self.text(depth + 1),
            "apply(%s, %s)" % (action, self.value(depth + 1) if depth < 3 else "xs"),
            "first(%s)" % self.pick("xs", "ys", "shared"),
            "(%s == %s)" % (self.integer(2), self.integer(2)),
        )

    def statement(self, depth):
        choice = self.random.random()
        if choice < 0.12:
            return "t = clip(%s);" % self.text()
        if choice < 0.20:
            return "u = clip(%s);" % self.text()
        if choice < 0.28:
            return "%s = %s;" % (self.pick("xs", "ys"), self.items())
        if choice < 0.33:
            return "m = %s;" % self.mapping()
        if choice < 0.47:
            return "list_append(%s, %s);" % (self.pick("xs", "ys", "shared"), self.value())
        if choice < 0.60:
            return "map_set(%s, %s, %s);" % (self.pick("m", "table"), self.pick('"k" + to_text(step)', self.text()), self.value())
        if choice < 0.65:
            return "map_remove(%s, \"k\" + to_text(%s));" % (self.pick("m", "table"), self.integer())
        if choice < 0.69:
            return "n = %s;" % self.integer()
        if choice < 0.72:
            return "latest = clip(%s);" % self.text()
        if choice < 0.76:
            target = self.pick("xs", "ys")
            return "if (length(%s) > 1) { list_set(%s, 1, %s); list_pop(%s); }" % (target, target, self.value(), target)
        if choice < 0.84:
            return "print(show(%s, 2));" % self.value()
        if depth < 2:
            self.serial += 1
            name = "i%d" % self.serial
            body = " ".join(self.statement(depth + 1) for _ in range(self.random.randint(1, 4)))
            if self.random.random() < 0.6:
                return "for (var %s = 0; %s < %d; %s = %s + 1) { %s step = step + 1; }" % (
                    name, name, self.random.randint(2, 12), name, name, body)
            return "if (%s %% 2 == 0) { let %s = %s; %s print(show(%s, 1)); }" % (
                self.integer(1), name, self.value(), body, name)
        return "print(to_text(length(xs)) + t);"

    def program(self):
        output = [PRELUDE]
        locals_ = 'var t = "t"; var u = "é"; var xs = [1]; var ys = [xs]; var m = map(); var n = 1; var step = 0;'
        for index in range(3):
            body = "\n    ".join(self.statement(1) for _ in range(self.random.randint(1, 4)))
            output.append("fn helper%d(p) {\n    %s\n    list_append(xs, p);\n    %s\n    return %s;\n}" % (
                index, locals_, body, self.pick("xs", "m", "t", "p", "[p, xs, m]")))
            self.functions = index + 1
        body = "\n        ".join(self.statement(0) for _ in range(self.random.randint(6, 14)))
        output.append(
            "fn main() {\n    %s\n    var round = 0;\n    while (round < %d) {\n        %s\n"
            "        trim(shared); trim(xs); trim(ys);\n"
            "        if (length(table) > 20) { prune(table); }\n"
            "        round = round + 1;\n    }\n"
            "    print(show(xs, 2)); print(show(ys, 2)); print(show(m, 2)); print(show(shared, 2)); print(show(table, 2)); print(latest);\n}"
            % (locals_, self.random.randint(3, 10), body))
        return "\n".join(output)


print(Generator(int(sys.argv[1])).program())
GENERATOR
