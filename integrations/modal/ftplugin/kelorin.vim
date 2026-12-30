" ==========================================================================
" KELORIN / Editing rules
"
" File     : integrations/modal/ftplugin/kelorin.vim
" Purpose  : Comments, four-space indentation, and import navigation.
"
" © Orbis Elite, Inc.
" ==========================================================================

if exists('b:did_ftplugin')
  finish
endif
let b:did_ftplugin = 1

setlocal comments=:// commentstring=//\ %s
setlocal expandtab shiftwidth=4 softtabstop=4 tabstop=4
setlocal formatoptions-=t formatoptions+=croql
" `gf` on an import opens the file, which is relative to the current one.
setlocal suffixesadd=.kn path^=.
setlocal include=^\\s*import
setlocal define=^\\s*\\(export\\s\\+\\)\\?\\(fn\\\|let\\\|var\\)\\s

let b:undo_ftplugin = 'setlocal comments< commentstring< expandtab< shiftwidth<'
      \ . ' softtabstop< tabstop< formatoptions< suffixesadd< path< include< define<'
