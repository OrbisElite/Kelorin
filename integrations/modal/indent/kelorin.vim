" ==========================================================================
" KELORIN / Indentation
"
" File     : integrations/modal/indent/kelorin.vim
" Purpose  : Indent by brace depth, exactly as `kelorin format` does.
"
" © Orbis Elite, Inc.
" ==========================================================================

if exists('b:did_indent')
  finish
endif
let b:did_indent = 1

setlocal indentexpr=KelorinIndent(v:lnum)
setlocal indentkeys=0{,0},!^F,o,O
let b:undo_indent = 'setlocal indentexpr< indentkeys<'

if exists('*KelorinIndent')
  finish
endif

" Braces inside strings and comments do not open blocks.
function! s:Structure(line) abort
  return substitute(a:line, '"\%(\\.\|[^"\\]\)*"\?\|//.*$', '', 'g')
endfunction

function! KelorinIndent(lnum) abort
  let l:previous = prevnonblank(a:lnum - 1)
  if l:previous == 0
    return 0
  endif
  let l:above = s:Structure(getline(l:previous))
  let l:closed = len(matchstr(l:above, '^\s*\zs}\+'))
  let l:change = count(l:above, '{') - count(l:above, '}') + l:closed
  let l:closing = len(matchstr(getline(a:lnum), '^\s*\zs}\+'))
  return max([0, indent(l:previous) + (l:change - l:closing) * shiftwidth()])
endfunction
