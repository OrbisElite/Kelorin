#!/bin/sh
# ==========================================================================
# KELORIN / Editor support installer
#
# File     : tests/editor-support.sh
# Purpose  : Install, update, and remove editor support in a temporary home.
# Contract : Never reads or writes the real home folder.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
work=$(mktemp -d)
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT HUP INT TERM

# A copy with spaces in its path; tests may change its files.
kit="$work/kit with space"
mkdir -p "$kit/scripts" "$kit/Packages"
cp "$root/scripts/install-editor-support.sh" "$kit/scripts/"
cp -R "$root/integrations" "$kit/integrations"

HOME="$work/home with space"
export HOME
unset XDG_CONFIG_HOME XDG_DATA_HOME
data="$HOME/.local/share"
manifest="$data/kelorin/editor-support.manifest"
modal="$HOME/.vim/pack/kelorin/start/kelorin"

fail() { printf 'FAIL: editor support: %s\n' "$1" >&2; exit 1; }
pass() { printf 'PASS: editor support %s\n' "$1"; }
install() { "${SHELL_UNDER_TEST:-sh}" "$kit/scripts/install-editor-support.sh" "$@" > "$work/output" 2>&1; }
snapshot() { (cd "$HOME" && find . -exec ls -ldn {} + | awk '{ print $1, $5, $6, $7, $8, $9, $10, $11 }' | sort; find . -type f -exec cksum {} + | sort); }

mkdir -p "$HOME"
snapshot > "$work/empty"
install
grep -q 'No supported editor folder' "$work/output" || fail 'empty home is not explained'
if install tree; then fail 'a named target that is missing must fail'; fi
if install --unknown; then fail 'unknown options must fail'; fi
snapshot | cmp -s - "$work/empty" || fail 'an empty home was changed'
pass 'leaves a home without editors alone'

mkdir -p "$HOME/.vim" "$HOME/.config/nvim" "$HOME/.emacs.d" "$HOME/.config/helix" \
    "$HOME/.config/sublime-text/Packages" "$HOME/Library/Application Support/TextMate" \
    "$data/gtksourceview-5" "$data/org.kde.syntax-highlighting/syntax"
printf 'set number\n' > "$HOME/.vimrc"
printf 'user\n' > "$data/org.kde.syntax-highlighting/syntax/kelorin.xml"
snapshot > "$work/before"
install --list
test "$(grep -vc ' not found: ' "$work/output")" -eq 8 || fail 'not every editor is listed'
install --dry-run
grep -q '  backup ' "$work/output" || fail 'the dry run hides the backup'
snapshot | cmp -s - "$work/before" || fail 'listing or a dry run changed files'
pass 'lists and previews without changes'

install
for file in "$modal/ftdetect/kelorin.vim" \
    "$HOME/.config/nvim/pack/kelorin/start/kelorin/lsp/kelorin.lua" \
    "$HOME/.emacs.d/kelorin/kelorin-mode.el" \
    "$HOME/.config/helix/runtime/queries/kelorin/highlights.scm" \
    "$HOME/.config/sublime-text/Packages/Kelorin/Syntaxes/Kelorin.tmLanguage" \
    "$HOME/Library/Application Support/TextMate/Bundles/Kelorin.tmbundle/info.plist" \
    "$data/gtksourceview-5/language-specs/kelorin.lang"; do
    test -f "$file" || fail "missing $file"
done
cmp -s "$root/integrations/desktop/kelorin.xml" "$data/org.kde.syntax-highlighting/syntax/kelorin.xml" ||
    fail 'a file in the way was not replaced'
grep -q user "$data/org.kde.syntax-highlighting/syntax/kelorin.xml.before-kelorin" || fail 'no backup'
test "$(cat "$HOME/.vimrc")" = 'set number' || fail 'user configuration was edited'
snapshot > "$work/installed"
install
snapshot | cmp -s - "$work/installed" || fail 'a second run changed files'
if grep -Eq '^  (install|update|backup)' "$work/output"; then fail 'a second run reports changes'; fi
pass 'installs with backups and is repeatable'

# A new version: one file changed, one gone. The user edited another one.
printf '" new\n' >> "$kit/integrations/modal/syntax/kelorin.vim"
rm "$kit/integrations/modal/indent/kelorin.vim"
printf '" mine\n' >> "$modal/ftplugin/kelorin.vim"
install modal
grep -q '" new' "$modal/syntax/kelorin.vim" || fail 'no update'
test ! -e "$modal/syntax/kelorin.vim.before-kelorin" || fail 'an own file was backed up'
test ! -e "$modal/indent/kelorin.vim" || fail 'an obsolete file remains'
grep -q '" mine' "$modal/ftplugin/kelorin.vim.before-kelorin" || fail 'user edits were lost'
test -f "$HOME/.config/nvim/pack/kelorin/start/kelorin/indent/kelorin.vim" || fail 'another target changed'
pass 'updates only its own files'

printf '" mine\n' >> "$HOME/.config/nvim/pack/kelorin/start/kelorin/syntax/kelorin.vim"
install --uninstall lisp
test ! -e "$HOME/.emacs.d/kelorin" || fail 'a named target was not removed'
test -f "$modal/syntax/kelorin.vim" || fail 'removal of one target removed another'
install --uninstall
grep -q '^  keep .*nvim.*syntax/kelorin.vim' "$work/output" || fail 'an edited file is not mentioned'
rm -r "$HOME/.config/nvim/pack"
# The edit made to the installed file above comes back as the user's file.
grep -q '" mine' "$modal/ftplugin/kelorin.vim" || fail 'the edited file was not restored'
rm -r "$HOME/.vim/pack"
(cd "$HOME" && find . | sort) > "$work/names"
if grep -q kelorin-new "$work/names"; then fail 'temporary files remain'; fi
test ! -e "$manifest" || fail 'the manifest remains'
test "$(cat "$data/org.kde.syntax-highlighting/syntax/kelorin.xml")" = user || fail 'the backup was not restored'
if grep -i kelorin "$work/names" | grep -v 'syntax/kelorin.xml$'; then fail 'files remain'; fi
pass 'removes everything it installed'

# A copy that fails half way must not lose the user's file.
if test "$(id -u)" -ne 0; then
    mkdir -p "$HOME/.config/helix/runtime/queries/kelorin"
    printf 'mine\n' > "$HOME/.config/helix/runtime/queries/kelorin/brackets.scm"
    chmod 000 "$kit/integrations/tree/queries/folds.scm"
    if install tree; then fail 'an unreadable source must fail'; fi
    chmod 644 "$kit/integrations/tree/queries/folds.scm"
    install tree || fail 'no recovery after a failure'
    install --uninstall
    test "$(cat "$HOME/.config/helix/runtime/queries/kelorin/brackets.scm")" = mine || fail 'a failure lost a file'
    pass 'recovers from an interrupted run'
fi

# A linked file belongs to the user, and so does its target.
printf 'dotfiles\n' > "$work/linked"
mkdir -p "$HOME/.config/emacs/kelorin"
ln -s "$work/linked" "$HOME/.config/emacs/kelorin/kelorin-mode.el"
XDG_CONFIG_HOME=relative install lisp
test "$(cat "$work/linked")" = dotfiles || fail 'wrote through a link'
install --uninstall
test -L "$HOME/.config/emacs/kelorin/kelorin-mode.el" || fail 'the link was not restored'
pass 'keeps linked files'

# The editor itself must find the installed files.
if command -v vim >/dev/null 2>&1; then
    install modal
    printf 'fn a() {}\n' > "$work/a.kn"
    vim -i NONE -n -es -c 'filetype plugin indent on' -c 'syntax on' -c "edit $work/a.kn" \
        -c "call writefile([&filetype, &commentstring, get(b:, 'current_syntax', '')], '$work/seen')" \
        -c 'qall!' </dev/null >/dev/null 2>&1 || true
    if test -f "$work/seen"; then
        test "$(tr '\n' ' ' < "$work/seen")" = 'kelorin // %s kelorin ' ||
            fail "the editor does not use the files: $(cat "$work/seen")"
        pass 'is found by an installed modal editor'
    fi
fi
