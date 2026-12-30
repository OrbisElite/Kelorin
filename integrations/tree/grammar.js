// ==========================================================================
// KELORIN / Tree grammar
//
// File     : integrations/tree/grammar.js
// Purpose  : Describe Kelorin for editors that keep a syntax tree.
// Maintain : Follow LANGUAGE_SPECIFICATION.md, then regenerate `src` and run
//            the corpus as described in README.md.
//
// © Orbis Elite, Inc.
// ==========================================================================

const LEVEL = {
  assignment: 1,
  or: 2,
  and: 3,
  equality: 4,
  comparison: 5,
  term: 6,
  factor: 7,
  unary: 8,
  postfix: 9,
};

const list = (rule) => seq(rule, repeat(seq(",", rule)));

module.exports = grammar({
  name: "kelorin",

  word: ($) => $.identifier,
  extras: ($) => [/\s/, $.comment],
  supertypes: ($) => [$.statement, $.expression],

  rules: {
    source_file: ($) =>
      repeat(choice($.import_declaration, $.export_declaration, $.statement)),

    import_declaration: ($) =>
      seq(
        "import",
        field("path", $.string),
        "as",
        field("alias", $.identifier),
        ";",
      ),

    export_declaration: ($) =>
      seq("export", choice($.function_declaration, $.binding)),

    statement: ($) =>
      choice(
        $.function_declaration,
        $.binding,
        $.block,
        $.if_statement,
        $.while_statement,
        $.for_statement,
        $.break_statement,
        $.continue_statement,
        $.return_statement,
        $.expression_statement,
        $.empty_statement,
      ),

    function_declaration: ($) =>
      seq(
        "fn",
        field("name", $.identifier),
        field("parameters", $.parameters),
        field("body", $.block),
      ),

    parameters: ($) => seq("(", optional(list($.identifier)), ")"),

    binding: ($) =>
      seq(
        field("kind", choice("let", "var")),
        field("name", $.identifier),
        optional(seq("=", field("value", $.expression))),
        ";",
      ),

    // A brace that begins a statement always opens a block, never a map.
    block: ($) => prec(1, seq("{", repeat($.statement), "}")),

    if_statement: ($) =>
      prec.right(
        seq(
          "if",
          field("condition", $.parenthesized_expression),
          field("consequence", $.statement),
          optional(seq("else", field("alternative", $.statement))),
        ),
      ),

    while_statement: ($) =>
      seq(
        "while",
        field("condition", $.parenthesized_expression),
        field("body", $.statement),
      ),

    for_statement: ($) =>
      seq(
        "for",
        "(",
        choice(
          field("start", choice($.binding, $.expression_statement)),
          ";",
        ),
        optional(field("condition", $.expression)),
        ";",
        optional(field("step", $.expression)),
        ")",
        field("body", $.statement),
      ),

    break_statement: () => seq("break", ";"),
    continue_statement: () => seq("continue", ";"),
    return_statement: ($) => seq("return", optional($.expression), ";"),
    expression_statement: ($) => seq($.expression, ";"),
    empty_statement: () => ";",

    expression: ($) =>
      choice(
        $.assignment,
        $.binary_expression,
        $.unary_expression,
        $.call_expression,
        $.member_expression,
        $.index_expression,
        $.parenthesized_expression,
        $.list,
        $.map,
        $.identifier,
        $.integer,
        $.float,
        $.string,
        $.boolean,
      ),

    assignment: ($) =>
      prec.right(
        LEVEL.assignment,
        seq(
          field("name", $.identifier),
          "=",
          field("value", $.expression),
        ),
      ),

    binary_expression: ($) =>
      choice(
        ...[
          [LEVEL.or, "||"],
          [LEVEL.and, "&&"],
          [LEVEL.equality, choice("==", "!=")],
          [LEVEL.comparison, choice("<", "<=", ">", ">=")],
          [LEVEL.term, choice("+", "-")],
          [LEVEL.factor, choice("*", "/", "%")],
        ].map(([level, operator]) =>
          prec.left(
            level,
            seq(
              field("left", $.expression),
              field("operator", operator),
              field("right", $.expression),
            ),
          ),
        ),
      ),

    unary_expression: ($) =>
      prec(
        LEVEL.unary,
        seq(
          field("operator", choice("!", "-")),
          field("operand", $.expression),
        ),
      ),

    call_expression: ($) =>
      prec(
        LEVEL.postfix,
        seq(field("function", $.expression), field("arguments", $.arguments)),
      ),

    arguments: ($) => seq("(", optional(list($.expression)), ")"),

    member_expression: ($) =>
      prec(
        LEVEL.postfix,
        seq(
          field("object", $.expression),
          ".",
          field("member", alias($.identifier, $.member_identifier)),
        ),
      ),

    index_expression: ($) =>
      prec(
        LEVEL.postfix,
        seq(
          field("object", $.expression),
          "[",
          field("index", $.expression),
          "]",
        ),
      ),

    parenthesized_expression: ($) => seq("(", $.expression, ")"),

    list: ($) => seq("[", optional(list($.expression)), "]"),
    map: ($) => seq("{", optional(list($.entry)), "}"),
    entry: ($) =>
      seq(field("key", $.expression), ":", field("value", $.expression)),

    boolean: () => choice("true", "false"),
    identifier: () => /[A-Za-z_][A-Za-z0-9_]*/,
    integer: () => /[0-9]+/,
    float: () => /[0-9]+(\.[0-9]+([eE][+-]?[0-9]+)?|[eE][+-]?[0-9]+)/,

    string: ($) =>
      seq(
        '"',
        repeat(choice($.string_content, $.escape_sequence)),
        token.immediate('"'),
      ),
    // Without this precedence `//` inside a string would begin a comment.
    string_content: () => token.immediate(prec(1, /[^"\\\r\n]+/)),
    escape_sequence: () => token.immediate(/\\[\\"nrt]/),

    comment: () => token(seq("//", /[^\n]*/)),
  },
});
