;;; kelorin-mode.el --- Major mode for Kelorin source -*- lexical-binding: t; -*-

;; © Orbis Elite, Inc.

;; Author: Yudhi Isman
;; Version: 0.7.0
;; Package-Requires: ((emacs "26.1"))
;; Keywords: languages

;;; Commentary:

;; Highlighting, indentation, and an index for Kelorin (.kn) source files.
;; Add the folder of this file to `load-path' and evaluate
;; (require 'kelorin-mode).  The language server is registered with the
;; built-in client when that client is loaded.
;;
;; The builtin list is written by integrations/grammars/sync.cjs.

;;; Code:

(defgroup kelorin nil
  "Editing Kelorin source."
  :group 'languages)

(defcustom kelorin-executable "kelorin"
  "Name or path of the program that provides the language server."
  :type 'string
  :risky t)

(defcustom kelorin-indent-offset 4
  "Spaces for each level of braces.  `kelorin format' uses four."
  :type 'integer
  :safe #'integerp)

(defconst kelorin--keywords
  '("fn" "let" "var" "if" "else" "while" "for" "break" "continue" "return"
    "import" "as" "export"))

(defconst kelorin--builtins
  '(
    ;; kelorin:builtins
    "print" "length" "type_of" "assert" "list_append" "list_pop" "list_set"
    "map" "map_set" "map_get" "map_has" "map_remove" "map_keys" "text_slice"
    "text_contains" "text_split" "text_join" "result_ok" "result_error"
    "result_is_ok" "result_value" "result_code" "result_message" "bytes"
    "bytes_from_text" "bytes_to_text" "bytes_to_list" "bytes_slice"
    "file_read_bytes" "file_read_text" "file_write_bytes" "file_write_text"
    "process_arguments" "file_write_parts" "path_canonical" "env_get"
    "stdin_read_bytes" "stdout_write_bytes" "stderr_write_bytes"
    "clock_now_ms" "sleep_ms" "tcp_connect" "tcp_listen" "tcp_accept"
    "tcp_read" "tcp_write" "tcp_close" "to_text" "to_integer" "float"
    "to_float" "float_truncate" "float_sqrt" "float_bits" "task_spawn"
    "task_join" "task_yield" "task_cancel" "task_current" "task_wait"
    "task_wake" "task_deadline" "clock_monotonic_ms" "tls_connect"
    "tls_identity" "tls_accept" "tls_finish"
    ;; kelorin:end
    ))

(defconst kelorin--name "[A-Za-z_][A-Za-z0-9_]*")

(defconst kelorin--font-lock
  `((,(concat "\\.\\s-*\\(" kelorin--name "\\)") 1 'default)
    (,(concat "\\_<fn\\s-+\\(" kelorin--name "\\)")
     1 font-lock-function-name-face)
    (,(concat "\\_<\\(?:let\\|var\\|as\\)\\s-+\\(" kelorin--name "\\)")
     1 font-lock-variable-name-face)
    (,(regexp-opt kelorin--keywords 'symbols) . font-lock-keyword-face)
    (,(regexp-opt '("true" "false") 'symbols) . font-lock-constant-face)
    (,(concat (regexp-opt kelorin--builtins 'symbols) "\\s-*(")
     1 font-lock-builtin-face)
    ("\\_<[0-9]+\\(?:\\.[0-9]+\\)?\\(?:[eE][-+]?[0-9]+\\)?"
     . font-lock-constant-face))
  "Highlighting rules.  Members come first so that they stay plain.")

(defvar kelorin-mode-syntax-table
  (let ((table (make-syntax-table)))
    (modify-syntax-entry ?_ "_" table)
    (modify-syntax-entry ?/ ". 12" table)
    (modify-syntax-entry ?\n ">" table)
    (modify-syntax-entry ?\" "\"" table)
    (modify-syntax-entry ?\\ "\\" table)
    (modify-syntax-entry ?' "." table)
    (dolist (operator '(?+ ?- ?* ?% ?< ?> ?= ?! ?& ?|))
      (modify-syntax-entry operator "." table))
    table))

(defun kelorin--brace-depth ()
  "Count the braces open at the start of the current line."
  (let ((open (nth 9 (syntax-ppss (line-beginning-position))))
        (depth 0))
    (dolist (position open depth)
      (when (eq (char-after position) ?{)
        (setq depth (1+ depth))))))

(defun kelorin-indent-line ()
  "Indent the current line as `kelorin format' does."
  (interactive)
  (let* ((depth (kelorin--brace-depth))
         (closing (save-excursion
                    (back-to-indentation)
                    (skip-chars-forward "}")))
         (column (* kelorin-indent-offset (max 0 (- depth closing)))))
    (if (<= (current-column) (current-indentation))
        (indent-line-to column)
      (save-excursion (indent-line-to column)))))

(defvar kelorin--index
  `(("Functions"
     ,(concat "^\\s-*\\(?:export\\s-+\\)?fn\\s-+\\(" kelorin--name "\\)") 1)
    ("Bindings"
     ,(concat "^\\(?:export\\s-+\\)?\\(?:let\\|var\\)\\s-+\\("
              kelorin--name "\\)")
     1)
    ("Modules"
     ,(concat "^import\\s-+\"[^\"\n]*\"\\s-+as\\s-+\\(" kelorin--name "\\)")
     1)))

;;;###autoload
(define-derived-mode kelorin-mode prog-mode "Kelorin"
  "Major mode for editing Kelorin source."
  (setq-local comment-start "// ")
  (setq-local comment-end "")
  (setq-local comment-start-skip "//+\\s-*")
  (setq-local indent-tabs-mode nil)
  (setq-local tab-width 4)
  (setq-local indent-line-function #'kelorin-indent-line)
  (setq-local electric-indent-chars
              (append "{}" electric-indent-chars))
  (setq-local imenu-generic-expression kelorin--index)
  (setq-local font-lock-defaults '(kelorin--font-lock)))

;;;###autoload
(add-to-list 'auto-mode-alist '("\\.kn\\'" . kelorin-mode))

(defvar eglot-server-programs)
(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs
               `(kelorin-mode . (,kelorin-executable "lsp"))))

(provide 'kelorin-mode)
;;; kelorin-mode.el ends here
