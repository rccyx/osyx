local opt = vim.opt
local keymap = vim.keymap.set

opt.number = true
opt.relativenumber = true
opt.autoindent = true
opt.shiftwidth = 4
opt.smarttab = true

opt.title = true
opt.background = "dark"
opt.termguicolors = true
opt.mouse = "a"

opt.hlsearch = false
opt.showmode = false
opt.ruler = false
opt.laststatus = 0
opt.showcmd = false
opt.showtabline = 0

opt.clipboard = "unnamedplus"

vim.cmd("filetype plugin indent on")
vim.cmd("syntax on")

-- the terminal background shows through
for _, group in ipairs({
    "Normal",
    "NormalFloat",
    "NormalNC",
    "SignColumn",
    "LineNr",
    "CursorLineNr",
    "FoldColumn",
    "Folded",
    "EndOfBuffer",
    "MsgArea",
    "ColorColumn",
    "WinSeparator",
    "FloatBorder",
    "Pmenu",
}) do
    vim.api.nvim_set_hl(0, group, { bg = "NONE" })
end

vim.g.mapleader = ","

keymap("n", "c", '"_c', {
    desc = "Change without replacing yank register",
})

keymap("n", "Y", "yy", {
    desc = "Yank entire line",
})

keymap("x", "Y", "y", {
    desc = "Yank selection",
})

keymap("n", "<C-z>", "u")
keymap("i", "<C-z>", "<C-o>u")
keymap("x", "<C-z>", "<Esc>u")

keymap("n", "<C-S-z>", "<C-r>")
keymap("i", "<C-S-z>", "<C-o><C-r>")
keymap("x", "<C-S-z>", "<Esc><C-r>")

keymap("n", "<C-y>", "<C-r>")
keymap("i", "<C-y>", "<C-o><C-r>")
keymap("x", "<C-y>", "<Esc><C-r>")

keymap("n", "<C-s>", ":update<CR>", {
    silent = true,
    desc = "Save",
})

keymap("i", "<C-s>", "<C-o>:update<CR>", {
    silent = true,
})

keymap("x", "<C-s>", "<Esc>:update<CR>gv", {
    silent = true,
})

keymap("n", "<C-p>", ":stop<CR>")
keymap("i", "<C-p>", "<C-o>:stop<CR>")
keymap("x", "<C-p>", "<Esc>:stop<CR>")

keymap("n", "<C-q>", ":q!<CR>")
keymap("i", "<C-q>", "<C-o>:q!<CR>")
keymap("x", "<C-q>", "<Esc>:q!<CR>")

keymap("n", "<leader>o", function()
    vim.opt_local.spell = not vim.opt_local.spell:get()
    vim.opt_local.spelllang = "en_us"
end, {
    desc = "Toggle English spell checking",
})

keymap("n", "S", ":%s//g<Left><Left>", {
    desc = "Substitute",
})
