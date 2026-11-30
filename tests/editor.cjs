// ==========================================================================
// KELORIN / Editor
//
// File     : tests/editor.cjs
// Purpose  : Verify editor contracts and regression behavior.
// Scope    : Independent, general-purpose Kelorin development.
//
// © Orbis Elite, Inc.
// ==========================================================================

/* © Orbis Elite, Inc. */
const fs = require('fs');
const path = require('path');
const assert = require('assert/strict');
const root = path.resolve(__dirname, '../integrations/editors');
const read = p => JSON.parse(fs.readFileSync(path.join(root, p), 'utf8'));
const manifest = read('package.json');
const language = manifest.contributes.languages[0];
assert.equal(language.id, 'kelorin');
assert.deepEqual(language.extensions, ['.kn']);
assert.equal(manifest.main, undefined);
assert.equal(manifest.browser, undefined);
for (const p of [language.configuration, language.icon.light, language.icon.dark,
  manifest.contributes.grammars[0].path, manifest.contributes.snippets[0].path,
  manifest.contributes.iconThemes[0].path]) assert(fs.statSync(path.join(root, p)).isFile());
const theme = read('kelorin-icon-theme.json');
assert.equal(theme.fileExtensions.kn, 'kelorin');
assert.equal(theme.languageIds.kelorin, 'kelorin');
assert.equal(theme.iconDefinitions.kelorin.iconPath, './Icons/kelorin-document.svg');
assert.equal(language.icon.light, './Icons/kelorin-document.svg');
assert.equal(language.icon.dark, './Icons/kelorin-document.svg');
for (const icon of Object.values(theme.iconDefinitions)) assert(fs.statSync(path.join(root, icon.iconPath)).isFile());
const documentIcon = fs.readFileSync(path.join(root, 'Icons/kelorin-document.svg'), 'utf8');
assert(documentIcon.includes('exterior Kelorin badge') || documentIcon.includes('Kelorin source document'));
assert(documentIcon.includes('© Orbis Elite, Inc.'));
const grammar = read('kelorin.tmLanguage.json');
assert.equal(grammar.scopeName, 'source.kelorin');
assert.deepEqual(grammar.fileTypes, ['kn']);
const repo = grammar.repository;
assert(new RegExp(repo.keywords.match).test('if'));
assert(new RegExp(repo.keywords.match).test('while'));
assert(new RegExp(repo.keywords.match).test('return'));
assert(!new RegExp(repo.keywords.match).test('functionality'));
assert(new RegExp(repo.storage.patterns[0].match).test('fn'));
assert(new RegExp(repo.storage.patterns[1].match).test('let'));
assert(new RegExp(repo.storage.patterns[1].match).test('var'));
assert(new RegExp(repo.constants.match).test('true'));
assert(!new RegExp(repo.constants.match).test('truth'));
assert(new RegExp(repo.numbers.match).test('42'));
assert(!new RegExp(repo.numbers.match).test('value42'));
assert(new RegExp(repo.operators.match).test('!='));
assert(!new RegExp(repo.operators.match).test('word'));
for (const keyword of ['import', 'as', 'export']) {
  assert(new RegExp(repo.keywords.match).test(keyword) || new RegExp(repo.imports.patterns[1].match).test(keyword));
}
assert(new RegExp(repo['function-definition'].match).test('fn main'));
assert(repo['function-definition'].captures['2'].name.includes('entity.name.function'));
for (const name of ['print', 'length', 'type_of', 'assert', 'list_append', 'list_pop', 'list_set', 'map', 'map_set', 'map_get', 'map_has', 'map_remove', 'map_keys', 'text_slice', 'text_contains', 'text_split', 'text_join', 'result_ok', 'result_error', 'result_is_ok', 'result_value', 'result_code', 'result_message', 'bytes', 'bytes_from_text', 'bytes_to_text', 'bytes_to_list', 'bytes_slice', 'file_read_bytes', 'file_read_text', 'file_write_bytes', 'file_write_text', 'file_write_parts', 'process_arguments', 'path_canonical'])
  assert(new RegExp(repo.builtins.match).test(name + '('), name);
const config = read(language.configuration);
assert(config.brackets.some(p => p[0] === '[' && p[1] === ']'));
assert(config.autoClosingPairs.some(p => p.open === '[' && p.close === ']'));
assert.equal(config.comments.lineComment, '//');
assert(config.autoClosingPairs.some(p => p.open === '"' && p.close === '"'));
const standalone = path.resolve(__dirname, '../integrations/grammars/kelorin.tmLanguage.json');
assert.deepEqual(JSON.parse(fs.readFileSync(standalone, 'utf8')).scopeName, 'source.kelorin');
console.log('PASS: editor contribution paths, language and icon mappings, rich grammar scopes, editing rules.');
console.log('Interactive editor installation and rendering remain pending.');
