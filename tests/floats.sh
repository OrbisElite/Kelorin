#!/bin/sh
# ==========================================================================
# KELORIN / Floating-point acceptance
#
# File     : tests/floats.sh
# Purpose  : Require float values, text, and failures to agree in every path.
# Contract : Both bytecode compilers and native output match the same text.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
suite=floats
. "$(dirname -- "$0")/parity.sh"

accept literals 'fn main() { print(1.5); print(0.0); print(1e3); print(2.5E-3); print(3e+2); print(007.50); print(-1.25); print(type_of(1.0)); }' '1.5\n0.0\n1000.0\n0.0025\n300.0\n7.5\n-1.25\nfloat'
accept arithmetic 'fn main() { print(0.1 + 0.2); print(1.0 - 0.9); print(1.1 * 1.1); print(1.0 / 3.0); print(7.5 % 2.0); print(-7.5 % 2.0); print(5.0 % -3.0); print(-(2.5)); }' '0.30000000000000004\n0.09999999999999998\n1.2100000000000002\n0.3333333333333333\n1.5\n-1.5\n2.0\n-2.5'
accept dynamic 'fn all(a, b) { print(a + b); print(a - b); print(a * b); print(a / b); print(a % b); print(-a); print(a < b); print(a <= b); print(a > b); print(a >= b); print(a == b); print(a != b); } fn main() { all(7.5, 2.0); all(7, 2); all(-1.5, -1.5); }' '9.5\n5.5\n15.0\n3.75\n1.5\n-7.5\nfalse\nfalse\ntrue\ntrue\nfalse\ntrue\n9\n5\n14\n3\n1\n-7\nfalse\nfalse\ntrue\ntrue\nfalse\ntrue\n-3.0\n0.0\n2.25\n1.0\n-0.0\n1.5\nfalse\ntrue\nfalse\ntrue\ntrue\nfalse'
accept half_known 'fn pass(v) { return v; } fn main() { print(pass(1.5) + 1.0); print(1.0 - pass(0.25)); print(pass(3) * 2); print(2 + pass(3)); print(pass(1.5) < 2.0); print(3 >= pass(3)); print(pass("a") + "b"); print("a" == pass("a")); print(pass(2.0) == 2.0); }' '2.5\n0.75\n6\n5\ntrue\ntrue\nab\ntrue\ntrue'
accept comparison 'fn main() { print(1.0 < 2.0); print(2.0 <= 2.0); print(-1.0 > 1.0); print(1.5 >= 1.6); print(1.5 == 1.5); print(1.5 != 1.5); print(-0.0 == 0.0); print(-2.0 < -1.0); }' 'true\ntrue\nfalse\nfalse\ntrue\nfalse\ntrue\ntrue'
accept text_layout 'fn main() { print(1e15); print(1e16); print(123456789012345680.0); print(0.0001); print(0.00001); print(1.5e-7); print(-1.5e300); print(9007199254740993.0); print(-0.0); print(100.0); }' '1000000000000000.0\n1e16\n1.2345678901234568e17\n0.0001\n1e-5\n1.5e-7\n-1.5e300\n9007199254740992.0\n-0.0\n100.0'
accept text_shortest 'fn main() { print(1.7976931348623157e308); print(5e-324); print(2.2250738585072014e-308); print(1125899906842624.25); print(1125899906842624.75); print(5.684341886080802e-14); print(0.1); print(1e23); print(9.5367431640625e-7); print(2e-400); }' '1.7976931348623157e308\n5e-324\n2.2250738585072014e-308\n1125899906842624.2\n1125899906842624.8\n5.6843418860808015e-14\n0.1\n1e23\n9.5367431640625e-7\n0.0'
accept to_float_values 'fn main() { let texts = ["0", "42", "-17", "3.25", "1e3", "1E-2", "-2.5e+1", "000.5"]; for (var i = 0; i < length(texts); i = i + 1) { print(result_value(to_float(texts[i]))); } }' '0.0\n42.0\n-17.0\n3.25\n1000.0\n0.01\n-25.0\n0.5'
accept to_float_errors 'fn main() { let texts = ["", "-", "+1.0", ".5", "5.", "1.e3", "1e", "1e+", " 1.0", "1.0 ", "1.5.2", "inf", "nan", "NaN", "infinity", "0x10", "1e999", "-1e999"]; for (var i = 0; i < length(texts); i = i + 1) { let r = to_float(texts[i]); assert(!result_is_ok(r)); if (result_code(r) != "invalid_float") { print(result_code(r)); print(texts[i]); } } print(result_message(to_float("x"))); print(result_message(to_float("1e999"))); }' 'float_range\n1e999\nfloat_range\n-1e999\nText is not a decimal number.\nNumber is outside the float range.'
accept conversion 'fn main() { print(float(3)); print(float(-9223372036854775808)); print(float(9007199254740993)); print(float_truncate(2.9)); print(float_truncate(-2.9)); print(float_truncate(-9223372036854775808.0)); print(float_truncate(9223372036854774784.0)); print(float_bits(1.0)); print(float_bits(-0.0)); print(float_sqrt(2.0)); print(float_sqrt(0.0)); }' '3.0\n-9.223372036854776e18\n9007199254740992.0\n2\n-2\n-9223372036854775808\n9223372036854774784\n4607182418800017408\n-9223372036854775808\n1.4142135623730951\n0.0'
accept containers 'fn main() { let xs = [1.5, 2.5, 3.0]; let m = {"pi": 3.14}; var sum = 0.0; for (var i = 0; i < length(xs); i = i + 1) { sum = sum + xs[i]; } print(sum / float(length(xs))); print(m["pi"]); print(to_text(m["pi"]) + "!"); }' '2.3333333333333335\n3.14\n3.14!'
accept loop_step 'fn main() { for (var x = 0.0; x < 1.0; x = x + 0.25) { print(x); } }' '0.0\n0.25\n0.5\n0.75'
accept member_unchanged 'fn main() { let a = [[7]]; print(a[0][0]); let m = {"x": 1}; print(m["x"]); }' '7\n1'
accept round_trip 'fn main() { var seed = 12345; for (var i = 0; i < 3000; i = i + 1) { seed = (seed * 1103515245 + 12345) % 2147483648; var x = float(seed) / 1000003.0; let shift = seed % 40; for (var k = 0; k < shift; k = k + 1) { if (i % 2 == 0) { x = x * 10.0; } else { x = x / 7.0; } } let t = to_text(x); assert(result_value(to_float(t)) == x); if (i % 100 == 0) { print(t); } } }' "$(cat "$root/tests/data/float-text.txt")"
accept long_running 'fn main() { var sum = 0.0; for (var i = 1; i <= 80000; i = i + 1) { let term = 1.0 / float(i); sum = sum + term; } print(sum); }' '11.867003828544558'

fails mixed_add 'fn pass(v) { return v; } fn main() { print(pass(1) + pass(1.0)); }' 'two integers or two floats' 'incompatible type'
fails mixed_compare 'fn pass(v) { return v; } fn main() { print(pass(1) < 1.5); }' 'two integers or two floats' 'incompatible type'
fails mixed_equal 'fn pass(v) { return v; } fn main() { print(pass(1) == pass(1.0)); }' 'same type' 'incompatible type'
fails overflow 'fn main() { print(1e308 * 10.0); }' 'float overflow' 'float overflow'
fails overflow_dynamic 'fn add(a, b) { return a + b; } fn main() { print(add(1.7e308, 1.7e308)); }' 'float overflow' 'float overflow'
fails divide_zero 'fn main() { print(1.0 / 0.0); }' 'division by zero' 'division by zero'
fails divide_zero_dynamic 'fn f(a, b) { return a / b; } fn main() { print(f(1.0, -0.0)); }' 'division by zero' 'division by zero'
fails integer_divide_dynamic 'fn f(a, b) { return a / b; } fn main() { print(f(1, 0)); }' 'division by zero' 'division by zero'
fails integer_overflow_dynamic 'fn f(a, b) { return a * b; } fn main() { print(f(9223372036854775807, 2)); }' 'integer overflow' 'integer overflow'
fails remainder_zero 'fn main() { print(1.0 % 0.0); }' 'division by zero' 'division by zero'
fails truncate_range 'fn main() { print(float_truncate(9223372036854775808.0)); }' 'integer overflow' 'integer overflow'
fails negative_root 'fn main() { print(float_sqrt(-1.0)); }' 'square root of a negative' 'square root of a negative'
fails float_argument 'fn pass(v) { return v; } fn main() { print(float(pass(1.0))); }' 'float requires an integer' 'incompatible type'

reject literal_range 'let x = 1e999;' 'float.*range'
reject trailing_point 'let x = 1.;' 'expected member name'
reject leading_point 'let x = .5;' 'expected an expression'
reject bare_exponent 'let x = 1e;' "expected ';' after"

cp "$root/library/math.kn" "$work/math.kn"
accept math_library 'import "math.kn" as math; fn main() { print(math.floor(-2.5)); print(math.floor(2.5)); print(math.ceiling(2.1)); print(math.ceiling(-2.1)); print(math.round(2.5)); print(math.round(-2.5)); print(math.round(0.49999999999999994)); print(math.floor(1e300)); print(math.absolute(-3)); print(math.absolute(-3.5)); print(math.minimum(2, 1)); print(math.maximum(1.5, 2.5)); print(math.clamp(9, 1, 5)); print(math.power(2, 62)); print(math.power(1.5, 3)); print(math.square_root(9.0)); print(math.pi); }' '-3.0\n2.0\n3.0\n-2.0\n3.0\n-3.0\n0.0\n1e300\n3\n3.5\n1\n2.5\n5\n4611686018427387904\n3.375\n3.0\n3.141592653589793'
printf 'Floating-point acceptance passed (%s checks).\n' "$count"
