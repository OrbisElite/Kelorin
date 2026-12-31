# Kelorin grammar

© Orbis Elite, Inc.

MIT-licensed grammar for Kelorin source files (`.kn`), scope
`source.kelorin`. The licence covers this folder only. The compiler and runtime have their own
licenses, MIT or Apache 2.0, named in the project `LICENSE`.

`kelorin.tmLanguage.json` is the only grammar edited by hand. After a change to
it, to the builtins, or to the snippets, update every copy:

```sh
node integrations/grammars/sync.cjs          # write the copies
node integrations/grammars/sync.cjs --check  # fail when one is out of date
```

`tests/editor.cjs` runs the same check, and `tests/editor-scopes.cjs` verifies
the scopes. The public copy at
[OrbisElite/kelorin-textmate](https://github.com/OrbisElite/kelorin-textmate)
is updated by hand.
