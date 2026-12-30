# Kelorin syntax tree grammar

© Orbis Elite, Inc.

For editors that parse source into a tree. `grammar.js` is the source; `src/` is
generated from it and committed so that users need only a C compiler.
`queries/` holds highlighting, indentation, folding, and symbol rules.

After changing `grammar.js`, run the parser generator's `generate` and `test`
commands in this folder. `test/corpus/` holds the expected trees.
