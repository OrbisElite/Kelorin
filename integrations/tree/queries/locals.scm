; KELORIN / Scopes and bindings
; © Orbis Elite, Inc.

[(source_file) (function_declaration) (block) (for_statement)] @local.scope

(parameters (identifier) @local.definition)
(binding name: (identifier) @local.definition)
(function_declaration name: (identifier) @local.definition)
(import_declaration alias: (identifier) @local.definition)

(identifier) @local.reference
