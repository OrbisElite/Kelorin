" ==========================================================================
" KELORIN / Highlighting
"
" File     : integrations/modal/syntax/kelorin.vim
" Purpose  : Highlight Kelorin source in modal terminal editors.
" Maintain : The builtin list is written by integrations/grammars/sync.cjs.
"
" © Orbis Elite, Inc.
" ==========================================================================

if exists('b:current_syntax')
  finish
endif

syntax case match

syntax match kelorinOperator "[-+*/%<>=!]\|&&\|||"
syntax match kelorinCall "\<\h\w*\ze\s*("
" Members start at the dot, so a member never looks like a keyword or builtin.
syntax match kelorinMember "\.\s*\h\w*"
syntax match kelorinMemberCall "\.\s*\h\w*\ze\s*("

syntax match kelorinNumber "\<\d\+"
syntax match kelorinFloat "\<\d\+\.\d\+\%([eE][-+]\?\d\+\)\?"
syntax match kelorinFloat "\<\d\+[eE][-+]\?\d\+"

syntax keyword kelorinConditional if else
syntax keyword kelorinRepeat while for
syntax keyword kelorinStatement break continue return
syntax keyword kelorinInclude import as
syntax keyword kelorinStorage let var export
syntax keyword kelorinDefine fn nextgroup=kelorinFunction skipwhite
syntax keyword kelorinBoolean true false
syntax match kelorinFunction "\h\w*" contained

" kelorin:builtins
syntax keyword kelorinBuiltin print length type_of assert list_append list_pop
syntax keyword kelorinBuiltin list_set map map_set map_get map_has map_remove
syntax keyword kelorinBuiltin map_keys text_slice text_contains text_split
syntax keyword kelorinBuiltin text_join result_ok result_error result_is_ok
syntax keyword kelorinBuiltin result_value result_code result_message bytes
syntax keyword kelorinBuiltin bytes_from_text bytes_to_text bytes_to_list
syntax keyword kelorinBuiltin bytes_slice file_read_bytes file_read_text
syntax keyword kelorinBuiltin file_write_bytes file_write_text
syntax keyword kelorinBuiltin process_arguments file_write_parts
syntax keyword kelorinBuiltin path_canonical env_get stdin_read_bytes
syntax keyword kelorinBuiltin stdout_write_bytes stderr_write_bytes
syntax keyword kelorinBuiltin clock_now_ms sleep_ms tcp_connect tcp_listen
syntax keyword kelorinBuiltin tcp_accept tcp_read tcp_write tcp_close to_text
syntax keyword kelorinBuiltin to_integer float to_float float_truncate
syntax keyword kelorinBuiltin float_sqrt float_bits task_spawn task_join
syntax keyword kelorinBuiltin task_yield task_cancel task_current task_wait
syntax keyword kelorinBuiltin task_wake task_deadline clock_monotonic_ms
syntax keyword kelorinBuiltin tls_connect tls_identity tls_accept tls_finish
" kelorin:end

syntax match kelorinBadEscape "\\." contained
syntax match kelorinEscape "\\[\\\"nrt]" contained
syntax region kelorinString start=+"+ skip=+\\.+ end=+"\|$+ oneline contains=kelorinEscape,kelorinBadEscape,@Spell
syntax keyword kelorinTodo TODO FIXME NOTE contained
syntax match kelorinComment "//.*$" contains=kelorinTodo,@Spell

highlight default link kelorinOperator Operator
highlight default link kelorinCall Function
highlight default link kelorinMemberCall Function
highlight default link kelorinMember Identifier
highlight default link kelorinNumber Number
highlight default link kelorinFloat Float
highlight default link kelorinConditional Conditional
highlight default link kelorinRepeat Repeat
highlight default link kelorinStatement Statement
highlight default link kelorinInclude Include
highlight default link kelorinStorage StorageClass
highlight default link kelorinDefine Keyword
highlight default link kelorinFunction Function
highlight default link kelorinBoolean Boolean
highlight default link kelorinBuiltin Special
highlight default link kelorinEscape SpecialChar
highlight default link kelorinBadEscape Error
highlight default link kelorinString String
highlight default link kelorinTodo Todo
highlight default link kelorinComment Comment

let b:current_syntax = 'kelorin'
