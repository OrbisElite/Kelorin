#!/bin/sh
# ==========================================================================
# KELORIN / Editor support installer
#
# File     : scripts/install-editor-support.sh
# Purpose  : Copy the Kelorin files into the editors a user already has.
# Contract : Writes only Kelorin files. Any other file in their place is moved
#            to a backup first. Editor configuration is never edited; the
#            steps that need it are printed.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu

usage() {
    cat <<'USAGE'
Usage: sh scripts/install-editor-support.sh [option] [target ...]

Install or update Kelorin support in every editor that is found, or only in
the named targets.

  --list       Show the targets and where they were found
  --dry-run    Show what would change and change nothing
  --uninstall  Remove what this script installed and restore backups
  --help       Show this text

Targets: modal, modal-lua, lisp, package, bundle, tree, desktop-xml, desktop-lang
USAGE
}

fail() { printf 'install-editor-support: %s\n' "$1" >&2; exit "${2:-1}"; }

mode=install
dry_run=false
names=
for argument in "$@"; do
    case "$argument" in
        --list) mode=list;;
        --dry-run) dry_run=true;;
        --uninstall) mode=uninstall;;
        --help|-h) usage; exit 0;;
        modal|modal-lua|lisp|package|bundle|tree|desktop-xml|desktop-lang) names="$names $argument ";;
        *) usage >&2; fail "unknown argument: $argument" 2;;
    esac
done

case "${HOME:-}" in /*) ;; *) fail 'HOME must be an absolute path';; esac
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sources="$root/integrations"
# Relative values are invalid and must be ignored.
config=$HOME/.config
data=$HOME/.local/share
case "${XDG_CONFIG_HOME:-}" in /*) config=$XDG_CONFIG_HOME;; esac
case "${XDG_DATA_HOME:-}" in /*) data=$XDG_DATA_HOME;; esac
support="$HOME/Library/Application Support"
state="$data/kelorin"
# One line for each installed file or created folder, separated by tabs:
#   file   <target> <checksum> <path> <backup or ->
#   folder <target> -          <path> -
manifest="$state/editor-support.manifest"
tab=$(printf '\t')

work=$(mktemp -d)
started=false
finish() {
    # A run that stopped half way must still know its files and backups.
    if $started && test -s "$work/new"; then
        mkdir -p "$state"
        cat "$work/new" "$work/old" > "$manifest"
    fi
    rm -rf "$work"
}
trap finish EXIT
trap 'exit 1' HUP INT TERM
: > "$work/new"
: > "$work/found"
if test -f "$manifest"; then cp "$manifest" "$work/old"; else : > "$work/old"; fi

exists() { test -e "$1" || test -L "$1"; }
checksum() { cksum < "$1" | tr ' ' ':'; }
report() { printf '  %-9s %s\n' "$1" "$2"; }
change() { if $dry_run; then :; else "$@"; fi; }

# The recorded value of one field (3: checksum, 5: backup) of a file.
recorded() {
    # The environment keeps backslashes in paths intact.
    KELORIN_PATH=$1 awk -F '\t' -v field="$2" \
        '$1 == "file" && $4 == ENVIRON["KELORIN_PATH"] { print $field; exit }' "$work/old"
}

# True when a file is as this script left it.
is_ours() {
    test -f "$1" && test ! -L "$1" && test "$(checksum "$1")" = "$(recorded "$1" 3)"
}

# Create a folder and remember each level that did not exist before.
make_folder() {
    if test -d "$1"; then return; fi
    make_folder "$(dirname -- "$1")"
    change mkdir "$1"
    printf 'folder\t%s\t-\t%s\t-\n' "$target" "$1" >> "$work/new"
}

free_backup_name() {
    backup="$1.before-kelorin"
    number=1
    while exists "$backup"; do
        number=$((number + 1))
        backup="$1.before-kelorin.$number"
    done
}

# Written before the change itself, so that no backup is ever forgotten.
remember_file() {
    printf 'file\t%s\t%s\t%s\t%s\n' \
        "$target" "$(checksum "$source")" "$destination" "$backup" >> "$work/new"
}

install_file() {
    source=$1
    destination=$2
    backup=$(recorded "$destination" 5)
    backup=${backup:--}
    if test -f "$destination" && test ! -L "$destination" && cmp -s "$source" "$destination"; then
        report unchanged "$destination"
        remember_file
    else
        if is_ours "$destination"; then
            report update "$destination"
            remember_file
        elif exists "$destination"; then
            free_backup_name "$destination"
            report backup "$backup"
            remember_file
            change mv "$destination" "$backup"
            report install "$destination"
        else
            report install "$destination"
            remember_file
        fi
        make_folder "$(dirname -- "$destination")"
        # An interrupted copy must not leave half a file under the real name.
        change cp "$source" "$destination.kelorin-new"
        change chmod 644 "$destination.kelorin-new"
        change mv -f "$destination.kelorin-new" "$destination"
    fi
}

# Remove one installed file unless the user changed it since.
remove_file() {
    if is_ours "$1"; then
        report remove "$1"
        change rm -f "$1"
    elif exists "$1"; then
        report keep "$1 (changed since installation)"
        return 0
    fi
    if test "$2" != - && exists "$2"; then
        report restore "$1"
        change mv "$2" "$1"
    fi
}

# offer <target> <folder or file that shows the editor is used> <source> <destination>
offer() {
    target=$1
    case "$names" in ''|*" $target "*) ;; *) return 0;; esac
    if test ! -e "$2"; then
        test "$mode" != list || printf '%-13s not found: %s\n' "$target" "$2"
        printf '%s\t%s\n' "$target" "$2" >> "$work/absent"
        return 0
    fi
    # Two signs of the same editor lead to one installation.
    if grep -Fqx "$target$tab$4" "$work/found"; then return 0; fi
    printf '%s\t%s\n' "$target" "$4" >> "$work/found"
    if test "$mode" = list; then
        printf '%-13s found: %s\n' "$target" "$4"
        return 0
    fi
    printf '%s\n' "$target"
    if test -f "$3"; then
        install_file "$3" "$4/$(basename -- "$3")"
        return 0
    fi
    (cd "$3" && find . -type f ! -name README.md ! -name '.*' | LC_ALL=C sort) > "$work/files"
    while IFS= read -r file; do
        install_file "$3/${file#./}" "$4/${file#./}"
    done < "$work/files"
}

offer_all() {
    : > "$work/absent"
    package=pack/kelorin/start/kelorin
    offer modal "$HOME/.vim" "$sources/modal" "$HOME/.vim/$package"
    offer modal "$HOME/.vimrc" "$sources/modal" "$HOME/.vim/$package"
    offer modal-lua "$config/nvim" "$sources/modal" "$config/nvim/$package"
    offer lisp "$config/emacs" "$sources/lisp" "$config/emacs/kelorin"
    offer lisp "$HOME/.emacs.d" "$sources/lisp" "$HOME/.emacs.d/kelorin"
    for folder in "$support/Sublime Text" "$config/sublime-text"; do
        offer package "$folder/Packages" "$sources/bundle" "$folder/Packages/Kelorin"
    done
    offer bundle "$support/TextMate" "$sources/bundle" "$support/TextMate/Bundles/Kelorin.tmbundle"
    offer tree "$config/helix" "$sources/tree/queries" "$config/helix/runtime/queries/kelorin"
    for sign in "$data/org.kde.syntax-highlighting" "$config/katerc" "$config/kwriterc"; do
        offer desktop-xml "$sign" "$sources/desktop/kelorin.xml" \
            "$data/org.kde.syntax-highlighting/syntax"
    done
    for version in 5 4 3.0; do
        offer desktop-lang "$data/gtksourceview-$version" "$sources/desktop/kelorin.lang" \
            "$data/gtksourceview-$version/language-specs"
    done
}

# True when a target takes part in this run.
selected() {
    if test "$mode" = uninstall; then
        case "$names" in ''|*" $1 "*) return 0;; *) return 1;; esac
    fi
    grep -q "^$1$tab" "$work/found"
}

# Files of an earlier version that this version no longer has are removed.
# Entries of targets that were not part of this run stay recorded.
settle_old_entries() {
    while IFS=$tab read -r kind target sum path backup; do
        if KELORIN_PATH=$path awk -F '\t' \
            '$4 == ENVIRON["KELORIN_PATH"] { found = 1 } END { exit !found }' "$work/new"; then
            continue
        fi
        if test "$kind" = file && selected "$target"; then
            remove_file "$path" "$backup"
        else
            printf '%s\t%s\t%s\t%s\t%s\n' "$kind" "$target" "$sum" "$path" "$backup" >> "$work/new"
        fi
    done < "$work/old"
}

# Remove folders this script created, innermost first, if nothing is left.
remove_folders() {
    grep '^folder' "$work/new" | LC_ALL=C sort -r -t "$tab" -k 4 > "$work/folders" || true
    while IFS=$tab read -r kind target sum path backup; do
        if selected "$target" && test -d "$path"; then
            change rmdir "$path" 2>/dev/null || true
        fi
    done < "$work/folders"
    # Keep only the folders that are still there.
    : > "$work/kept"
    while IFS=$tab read -r kind target sum path backup; do
        if test "$kind" = file || test -d "$path"; then
            printf '%s\t%s\t%s\t%s\t%s\n' "$kind" "$target" "$sum" "$path" "$backup" >> "$work/kept"
        fi
    done < "$work/new"
    mv "$work/kept" "$work/new"
}

save_manifest() {
    if $dry_run; then return 0; fi
    started=false
    if grep -q '^file' "$work/new"; then
        LC_ALL=C sort -u "$work/new" > "$work/sorted"
        if cmp -s "$work/sorted" "$manifest"; then return 0; fi
        mkdir -p "$state"
        cp "$work/sorted" "$manifest.new"
        mv -f "$manifest.new" "$manifest"
    else
        rm -f "$manifest"
        rmdir "$state" 2>/dev/null || true
    fi
}

next_steps() {
    has() { grep -q "^$1$tab" "$work/found"; }
    printf '\nNext steps:\n'
    if has modal-lua; then
        printf '%s\n' '  modal-lua: add  vim.lsp.enable("kelorin")  to your configuration for the language server.'
    fi
    if has lisp; then
        awk -F '\t' '$1 == "lisp" {
            printf "  lisp: add  (add-to-list (quote load-path) \"%s\") (require (quote kelorin-mode))  to your configuration.\n", $2
        }' "$work/found"
    fi
    if has tree; then
        printf '  tree: append %s to your language file with the grammar path\n' "$sources/servers/language.toml"
        printf '        %s, then build the grammars.\n' "$sources/tree"
    fi
    if has package || has desktop-xml; then
        printf '  language server settings to copy: %s\n' "$sources/servers"
    fi
    printf '  Editors that install extension packages: choose %s\n' "$root/Packages/Kelorin-Language.vsix"
    if ! command -v kelorin >/dev/null 2>&1; then
        printf '%s\n' '  The kelorin program is not on PATH. The language server needs it.'
    fi
}

if test "$mode" = uninstall; then
    settle_old_entries
    remove_folders
    save_manifest
    if $dry_run; then
        printf '%s\n' 'Dry run: nothing was changed.'
    else
        printf '%s\n' 'Kelorin editor support removed. Lines you added to your own configuration remain.'
    fi
    exit 0
fi

if test "$mode" = install && ! $dry_run; then started=true; fi
offer_all
if test "$mode" = list; then exit 0; fi
if test ! -s "$work/found"; then
    printf '%s\n' 'No supported editor folder was found. Looked for:'
    cut -f 2 "$work/absent" | sed 's/^/  /'
    # Asking for a target by name and not getting it is a failure.
    test -z "$names" || exit 1
fi
settle_old_entries
save_manifest
next_steps
if $dry_run; then printf '%s\n' 'Dry run: nothing was changed.'; fi
