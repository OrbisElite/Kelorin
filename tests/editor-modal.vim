" ==========================================================================
" KELORIN / Modal terminal editor files
"
" File     : tests/editor-modal.vim
" Purpose  : Load the runtime files as an editor does and check recognition,
"            highlighting, and indentation.
" Contract : Called by tests/editor-modal.sh, which sets the environment.
"
" © Orbis Elite, Inc.
" ==========================================================================

set nocompatible nomodeline noswapfile encoding=utf-8 shiftwidth=4
execute 'set runtimepath^=' . fnameescape($KELORIN_MODAL)
filetype plugin indent on
syntax on

let s:problems = []
let s:checked = 0

function! s:Expect(name, actual, wanted) abort
  let s:checked += 1
  if a:actual !=# a:wanted
    call add(s:problems, printf('%s: expected %s, found %s', a:name, string(a:wanted), string(a:actual)))
  endif
endfunction

function! s:CheckHighlighting() abort
  execute 'edit' fnameescape($KELORIN_WORK . '/new file.kn')
  call s:Expect('file type', &filetype, 'kelorin')
  call s:Expect('comments', &commentstring, '// %s')
  let l:examples = [
        \ ['|return 1;', 'kelorinStatement'],
        \ ['print("|return");', 'kelorinString'],
        \ ['print("a|\n");', 'kelorinEscape'],
        \ ['a; // |return', 'kelorinComment'],
        \ ['print("|// text");', 'kelorinString'],
        \ ['|print(1);', 'kelorinBuiltin'],
        \ ['tools.|print(1);', 'kelorinMemberCall'],
        \ ['tools.|return;', 'kelorinMember'],
        \ ['fn |add(a) {}', 'kelorinFunction'],
        \ ['a = |1.5e3;', 'kelorinFloat'],
        \ ['a = |true;', 'kelorinBoolean'],
        \ ['|returned;', ''],
        \ ['print("a|\q");', 'kelorinBadEscape'],
        \ ]
  call setline(1, map(copy(l:examples), 'substitute(v:val[0], "|", "", "")'))
  let l:line = 0
  for [l:marked, l:group] in l:examples
    let l:line += 1
    let l:found = synIDattr(synID(l:line, stridx(l:marked, '|') + 1, 1), 'name')
    call s:Expect(l:marked, l:found, l:group)
  endfor
  bwipeout!
endfunction

" Indenting formatted source again must change nothing, even when all of its
" indentation was lost.
function! s:CheckIndentation() abort
  for l:file in split($KELORIN_FILES, "\n")
    execute 'edit' fnameescape(l:file)
    let l:wanted = getline(1, '$')
    silent %s/^\s\+//e
    silent normal! gg=G
    call s:Expect('indentation of ' . l:file, getline(1, '$') ==# l:wanted, 1)
    bwipeout!
  endfor
endfunction

try
  call s:CheckHighlighting()
  call s:CheckIndentation()
catch
  call add(s:problems, v:exception . ' at ' . v:throwpoint)
endtry
call writefile(s:problems + ['checked ' . s:checked], $KELORIN_WORK . '/result')
qall!
