#!/bin/sh
# ==========================================================================
# KELORIN / Loop control acceptance
#
# File     : tests/loops.sh
# Purpose  : Require for, break, and continue to agree in every compiler path.
# Contract : Both bytecode compilers and native output match the same text.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
suite=loop
. "$(dirname -- "$0")/parity.sh"

accept for_basic 'fn main() { for (var i = 0; i < 4; i = i + 1) { print(i); } }' '0\n1\n2\n3'
accept for_never 'fn main() { for (var i = 9; i < 4; i = i + 1) { print(i); } print("none"); }' 'none'
accept for_scope 'fn main() { let i = 70; for (var i = 0; i < 2; i = i + 1) { let i = 5; print(i); } print(i); }' '5\n5\n70'
accept for_outer 'fn main() { var i = 1; for (i = 5; i < 7; i = i + 1) { } print(i); }' '7'
accept for_empty_clauses 'fn main() { var i = 0; for (;;) { i = i + 1; if (i == 6) { break; } } print(i); }' '6'
accept for_no_step 'fn main() { for (var i = 0; i < 3;) { print(i); i = i + 1; } }' '0\n1\n2'
accept for_logical_step 'fn main() { var on = true; var n = 0; for (var i = 0; i < 5 && on; on = i < 3 && (n < 9 || false)) { i = i + 1; n = n + i; } print(n); print(on); }' '6\nfalse'
accept for_continue 'fn main() { var sum = 0; for (var i = 0; i < 10; i = i + 1) { if (i % 2 == 0) { continue; } let odd = i; sum = sum + odd; } print(sum); }' '25'
accept while_break 'fn main() { var i = 0; while (true) { let next = i + 1; { let inner = next; if (inner > 4) { let found = inner; print(found); break; } } i = next; } print(i); }' '5\n4'
accept while_continue 'fn main() { var i = 0; var sum = 0; while (i < 6) { i = i + 1; { let skip = i % 3 == 0; if (skip) { continue; } } sum = sum + i; } print(sum); }' '12'
accept unbraced 'fn main() { for (var i = 0; ; i = i + 1) { if (i == 1) continue; if (i > 3) break; else print(i); } }' '0\n2\n3'
accept nested 'fn main() { for (var i = 0; i < 4; i = i + 1) { if (i == 2) { continue; } for (var j = 0; j < 9; j = j + 1) { if (j == 2) { break; } print(i * 10 + j); } } }' '0\n1\n10\n11\n30\n31'
accept mixed 'fn main() { var rows = 0; while (true) { for (;;) { rows = rows + 1; if (rows % 3 == 0) { break; } } if (rows >= 9) { break; } } print(rows); }' '9'
accept return_inside 'fn find(items, wanted) { for (var i = 0; i < length(items); i = i + 1) { { let item = items[i]; if (item == wanted) { return i; } } } return 0 - 1; } fn main() { print(find([4, 5, 6], 6)); print(find([4], 9)); }' '2\n-1'
accept values_kept 'fn main() { let kept = []; for (var i = 0; i < 6; i = i + 1) { let text = text_slice("abcdef", i, i + 1); if (i == 1) { continue; } if (i == 4) { break; } list_append(kept, text); } print(text_join(kept, "")); }' 'acd'

# These programs allocate far more than they keep, and leave every block through
# break or continue. Values from an abandoned block must not accumulate.

accept continue_releases 'fn main() { var seen = 0; for (var i = 0; i < 40000; i = i + 1) { let text = text_slice("abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz", 0, 50); let more = [i, i, i, i, i, i, i, i]; seen = seen + length(text) + length(more); if (i >= 0) { continue; } print("unreachable"); } print(seen); }' '2320000'
accept break_releases 'fn main() { var seen = 0; for (var i = 0; i < 40000; i = i + 1) { while (true) { let text = text_slice("abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz", 0, 50); { let more = [i, i, i, i, i, i, i, i]; seen = seen + length(text) + length(more); break; } } } print(seen); }' '2320000'

# Closures and module-level loops are bytecode features outside native profile 3.

native=false
accept closure_scope 'let made = []; for (var i = 0; i < 3; i = i + 1) { let fixed = i; fn get() { return fixed; } list_append(made, get); if (i == 1) { break; } } print(length(made)); print(made[0]()); print(made[1]());' '2\n0\n1'
accept function_in_loop 'while (true) { fn inner() { for (;;) { break; } return 7; } print(inner()); break; }' '7'

accept beyond_million 'fn main() { var total = 0; for (var i = 0; i < 3000000; i = i + 1) { if (i % 2 == 0) { continue; } total = total + 1; } print(total); }' '1500000'
accept deep_calls 'fn depth(n) { if (n == 0) { return 0; } return 1 + depth(n - 1); } fn main() { print(depth(2000)); }' '2000'
accept name_in_later_scope 'let name = 1; fn main() { for (var i = 0; i < 2; i = i + 1) { print(name); let other = 5; { let name = other + i; print(name); } print(name); } }' '1\n5\n1\n1\n6\n1'
fails endless_calls 'fn again(n) { return again(n + 1); } fn main() { print(again(0)); }' 'call depth limit' 'call limit exceeded'

reject break_outside 'fn main() { break; }' 'break.*loop'
reject continue_outside 'continue;' 'continue.*loop'
reject break_across_function 'fn main() { while (true) { fn inner() { break; } } }' 'break.*loop'
reject after_loop 'fn main() { for (;;) { break; } continue; }' 'continue.*loop'
reject for_missing_clause 'fn main() { for (var i = 0; i < 3) { } }' "expected ';' after for condition"
reject break_semicolon 'fn main() { while (true) { break } }' "expected ';' after break"
reject reserved_name 'let for = 1;' 'expected binding name'
reject export_in_for 'for (export let i = 0;;) { }' 'expected an expression'
printf 'Loop control acceptance passed (%s checks).\n' "$count"
