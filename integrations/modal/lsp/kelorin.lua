-- ==========================================================================
-- KELORIN / Language server client
--
-- File     : integrations/modal/lsp/kelorin.lua
-- Purpose  : Describe `kelorin lsp` to editors with a built-in client.
-- Use      : Add `vim.lsp.enable("kelorin")` to the editor configuration.
--
-- © Orbis Elite, Inc.
-- ==========================================================================

return {
  cmd = { "kelorin", "lsp" },
  filetypes = { "kelorin" },
  root_markers = { "kelorin.project", ".git" },
}
