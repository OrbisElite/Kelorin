#!/bin/sh
# ==========================================================================
# KELORIN / Map literal and conversion acceptance
#
# File     : tests/values.sh
# Purpose  : Require map literals and text conversion to agree in every path.
# Contract : Both bytecode compilers and native output match the same text.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
suite=values
. "$(dirname -- "$0")/parity.sh"

accept map_literal 'fn main() { let m = {"b": 2, "a": 1}; print(length(m)); print(m["a"]); print(text_join(map_keys(m), ",")); }' '2\n1\nb,a'
accept map_empty 'fn main() { let m = {}; print(length(m)); print(type_of(m)); map_set(m, "x", 1); print(m["x"]); }' '0\nmap\n1'
accept map_nested 'fn main() { let m = {"list": [1, {"deep": "yes"}], "map": {"n": 7}}; print(m["list"][1]["deep"]); print(m["map"]["n"]); }' 'yes\n7'
accept map_keys_computed 'fn main() { let name = "k"; let m = {name: 1, name + "2": 2, ("k3"): 3}; print(text_join(map_keys(m), ",")); }' 'k,k2,k3'
accept map_duplicate 'fn main() { let m = {"a": 1, "b": 2, "a": 3}; print(length(m)); print(m["a"]); print(text_join(map_keys(m), ",")); }' '2\n3\na,b'
accept map_postfix 'fn main() { print({"a": 5}["a"]); print(length({"a": 1, "b": 2})); }' '5\n2'
accept map_identity 'fn main() { let m = {}; let same = m; print(m == same); print({} == {}); }' 'true\nfalse'
accept map_fresh 'fn main() { let all = []; for (var i = 0; i < 3; i = i + 1) { let m = {"n": i}; list_append(all, m); } print(all[0]["n"] + all[2]["n"]); }' '2'
accept map_order 'fn note(log, value) { list_append(log, to_text(value)); return to_text(value); } fn main() { let log = []; let m = {note(log, 1): note(log, 2), note(log, 3): note(log, 4)}; print(text_join(log, "")); print(m["3"]); }' '1234\n4'
accept map_return 'fn make(n) { return {"n": n, "double": n * 2}; } fn main() { print(make(4)["double"]); }' '8'
accept map_released 'fn main() { var seen = 0; for (var i = 0; i < 40000; i = i + 1) { let m = {"first": i, "second": [i, i, i, i], "third": "text"}; seen = seen + length(m); } print(seen); }' '120000'
accept block_unchanged 'fn main() { { } { let a = 1; print(a); } }' '1'

accept to_text_values 'fn main() { print(to_text(0)); print(to_text(42) + "!"); print(to_text(-17)); print(to_text(true) + to_text(false)); print(to_text("same")); print(type_of(to_text(1))); }' '0\n42!\n-17\ntruefalse\nsame\ntext'
accept to_text_limits 'fn main() { print(to_text(9223372036854775807)); print(to_text(-9223372036854775808)); print(length(to_text(-9223372036854775808))); }' '9223372036854775807\n-9223372036854775808\n20'
accept to_text_dynamic 'fn show(v) { return "[" + to_text(v) + "]"; } fn main() { let items = [1, true, "x"]; for (var i = 0; i < length(items); i = i + 1) { print(show(items[i])); } }' '[1]\n[true]\n[x]'
accept to_integer_values 'fn main() { let texts = ["0", "42", "-17", "-0", "0007", "9223372036854775807", "-9223372036854775808"]; for (var i = 0; i < length(texts); i = i + 1) { print(result_value(to_integer(texts[i]))); } }' '0\n42\n-17\n0\n7\n9223372036854775807\n-9223372036854775808'
accept to_integer_errors 'fn main() { let texts = ["", "-", "+1", " 1", "1 ", "1.5", "--1", "1x", "٣", "99999999999999999999x", "9223372036854775808", "-9223372036854775809", "99999999999999999999999999"]; for (var i = 0; i < length(texts); i = i + 1) { let r = to_integer(texts[i]); assert(!result_is_ok(r)); print(result_code(r)); } print(result_message(to_integer("x"))); print(result_message(to_integer("9223372036854775808"))); }' 'invalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninvalid_integer\ninteger_range\ninteger_range\ninteger_range\nText is not a decimal integer.\nInteger is outside the signed 64-bit range.'
accept round_trip 'fn main() { var n = 1; for (var i = 0; i < 62; i = i + 1) { assert(result_value(to_integer(to_text(n))) == n); assert(result_value(to_integer(to_text(0 - n))) == 0 - n); n = n * 2; } print(n); }' '4611686018427387904'
accept conversion_released 'fn main() { var seen = 0; for (var i = 0; i < 100000; i = i + 1) { let t = to_text(i); seen = seen + length(t); } print(seen); }' '488890'

fails map_key_type 'fn pick(v) { return v; } fn main() { let m = {pick(1): 2}; }' 'map key must be text' 'incompatible type'
fails to_text_type 'fn main() { to_text([1]); }' 'to_text requires' 'incompatible type'
fails to_integer_type 'fn pick(v) { return v; } fn main() { to_integer(pick(1)); }' 'to_integer requires text' 'incompatible type'

# Random insertions, replacements, and removals must agree with a plain list.

accept map_model 'fn main() { let m = map(); let shadow = []; var seed = 7; var live = 0; for (var i = 0; i < 1500; i = i + 1) { list_append(shadow, -1); } for (var i = 0; i < 40000; i = i + 1) { seed = (seed * 1103515245 + 12345) % 2147483648; let n = seed / 1000 % 1500; let key = "key-" + to_text(n) + "-with-a-long-tail"; let phase = i / 5000 % 2; assert(map_has(m, key) == (shadow[n] >= 0)); if (shadow[n] >= 0) { assert(m[key] == shadow[n]); } if (seed / 7 % 10 < 3 + phase * 5) { if (map_remove(m, key)) { live = live - 1; } list_set(shadow, n, -1); } else { if (shadow[n] < 0) { live = live + 1; } map_set(m, key, i); list_set(shadow, n, i); } assert(length(m) == live); } let keys = map_keys(m); var sum = 0; for (var i = 0; i < length(keys); i = i + 1) { sum = (sum * 31 + m[keys[i]]) % 1000003; } print(live); print(sum); print(keys[0]); print(keys[length(keys) - 1]); }' '324\n529475\nkey-1015-with-a-long-tail\nkey-1151-with-a-long-tail'

reject map_colon 'fn main() { let m = {"a" 1}; }' "expected ':' after map key"
reject map_trailing 'fn main() { let m = {"a": 1,}; }' 'expected an expression'
reject map_open 'fn main() { let m = {"a": 1; }' "expected '}' after map entries"
reject statement_map '{"a": 1};' 'expected'
printf 'Map literal and conversion acceptance passed (%s checks).\n' "$count"
