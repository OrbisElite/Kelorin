; KELORIN / Highlighting
; © Orbis Elite, Inc.
; The builtin list is written by integrations/grammars/sync.cjs.
; Later patterns win, so general rules come first.

(identifier) @variable
(member_identifier) @property
(parameters (identifier) @variable.parameter)
(binding kind: "let" name: (identifier) @constant)
(import_declaration alias: (identifier) @module)

(function_declaration name: (identifier) @function)
(call_expression function: (identifier) @function)
(call_expression
  function: (member_expression member: (member_identifier) @function))

((call_expression function: (identifier) @function.builtin)
  (#any-of? @function.builtin
    ; kelorin:builtins
    "print" "length" "type_of" "assert" "list_append" "list_pop" "list_set"
    "map" "map_set" "map_get" "map_has" "map_remove" "map_keys" "text_slice"
    "text_contains" "text_split" "text_join" "result_ok" "result_error"
    "result_is_ok" "result_value" "result_code" "result_message" "bytes"
    "bytes_from_text" "bytes_to_text" "bytes_to_list" "bytes_slice"
    "file_read_bytes" "file_read_text" "file_write_bytes" "file_write_text"
    "process_arguments" "file_write_parts" "path_canonical" "env_get"
    "stdin_read_bytes" "stdout_write_bytes" "stderr_write_bytes"
    "clock_now_ms" "sleep_ms" "tcp_connect" "tcp_listen" "tcp_accept"
    "tcp_read" "tcp_write" "tcp_close" "to_text" "to_integer" "float"
    "to_float" "float_truncate" "float_sqrt" "float_bits" "task_spawn"
    "task_join" "task_yield" "task_cancel" "task_current" "task_wait"
    "task_wake" "task_deadline" "clock_monotonic_ms" "tls_connect"
    "tls_identity" "tls_accept" "tls_finish"
    ; kelorin:end
  ))

[
  "if"
  "else"
  "while"
  "for"
  "break"
  "continue"
  "return"
] @keyword.control

["import" "as" "export"] @keyword.import
"fn" @keyword.function
["let" "var"] @keyword

[
  "="
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "+"
  "-"
  "*"
  "/"
  "%"
  "!"
  "&&"
  "||"
] @operator

["(" ")" "[" "]" "{" "}"] @punctuation.bracket
["," ";" ":" "."] @punctuation.delimiter

(boolean) @boolean
(integer) @number
(float) @number
(string) @string
(escape_sequence) @string.escape
(comment) @comment
