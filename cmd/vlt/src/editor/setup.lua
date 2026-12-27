local opt = vim.opt
local keymap = vim.keymap.set

-- Editor
opt.loadplugins = false
opt.modeline = false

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

-- Private editing
opt.swapfile = false
opt.backup = false
opt.writebackup = false
opt.undofile = false
opt.shadafile = "NONE"
opt.shelltemp = false
opt.autoread = false
opt.fixendofline = false

-- System clipboard
opt.clipboard = "unnamedplus"

-- Native filetype support, no external plugins.
vim.cmd("filetype plugin indent on")
vim.cmd("syntax on")

-- Match the terminal background.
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

-- Leader
vim.g.mapleader = ","

-- Editing
keymap("n", "c", '"_c', {
    desc = "Change without replacing yank register",
})

keymap("n", "Y", "yy", {
    desc = "Yank entire line",
})

keymap("x", "Y", "y", {
    desc = "Yank selection",
})

-- Placeholder navigation
keymap("n", ",,", ":keepjumps /<++><CR>ca<", {
    desc = "Jump to next placeholder",
})

keymap("i", ",,", "<Esc>:keepjumps /<++><CR>ca<", {
    desc = "Jump to next placeholder",
})

-- Undo
keymap("n", "<C-z>", "u")
keymap("i", "<C-z>", "<C-o>u")
keymap("x", "<C-z>", "<Esc>u")

-- Redo
keymap("n", "<C-S-z>", "<C-r>")
keymap("i", "<C-S-z>", "<C-o><C-r>")
keymap("x", "<C-S-z>", "<Esc><C-r>")

keymap("n", "<C-y>", "<C-r>")
keymap("i", "<C-y>", "<C-o><C-r>")
keymap("x", "<C-y>", "<Esc><C-r>")

-- Save
keymap("n", "<C-s>", ":update<CR>", {
    silent = true,
    desc = "Save encrypted file",
})

keymap("i", "<C-s>", "<C-o>:update<CR>", {
    silent = true,
})

keymap("x", "<C-s>", "<Esc>:update<CR>gv", {
    silent = true,
})

-- Suspend
keymap("n", "<C-p>", ":stop<CR>")
keymap("i", "<C-p>", "<C-o>:stop<CR>")
keymap("x", "<C-p>", "<Esc>:stop<CR>")

-- Quit without saving unsaved changes
keymap("n", "<C-q>", ":q!<CR>")
keymap("i", "<C-q>", "<C-o>:q!<CR>")
keymap("x", "<C-q>", "<Esc>:q!<CR>")

-- Spell checking
keymap("n", "<leader>o", function()
    vim.opt_local.spell = not vim.opt_local.spell:get()
    vim.opt_local.spelllang = "en_us"
end, {
    desc = "Toggle English spell checking",
})

-- Substitution
keymap("n", "S", ":%s//g<Left><Left>", {
    desc = "Substitute",
})

-- Save protocol
local function commit()
    local request = assert(
        vim.uv.fs_open(vim.env.VLT_SAVE_REQUEST, "w", 0)
    )

    local response, open_error = vim.uv.fs_open(
        vim.env.VLT_SAVE_REPLY,
        "r",
        0
    )

    if not response then
        vim.uv.fs_close(request)
        error(open_error)
    end

    local result, failure = pcall(function()
        assert(vim.uv.fs_write(request, "w", -1))

        local reply = ""

        while not reply:find("\n", 1, true) do
            local data = assert(vim.uv.fs_read(response, 4096, -1))

            if data == "" then
                error("vlt closed before replying to the save")
            end

            reply = reply .. data
        end

        if reply ~= "\n" then
            error(reply:sub(1, -2))
        end
    end)

    vim.uv.fs_close(request)
    vim.uv.fs_close(response)

    if not result then
        error(failure)
    end
end

-- VLT-controlled saving. Never write plaintext to the original buffer path.
vim.api.nvim_create_autocmd("BufReadPost", {
    once = true,

    callback = function(event)
        local buffer = event.buf

        vim.api.nvim_create_autocmd("BufWriteCmd", {
            buffer = buffer,

            callback = function()
                local saved, failure = pcall(function()
                    local candidate = vim.fn.fnameescape(
                        vim.env.VLT_EDIT_CANDIDATE
                    )

                    vim.cmd(
                        "silent noautocmd keepalt write! " .. candidate
                    )

                    commit()
                end)

                vim.bo[buffer].modified = not saved

                if not saved then
                    error(failure)
                end

                vim.api.nvim_echo({
                    { "Saved to vlt" },
                }, false, {})
            end,
        })
    end,
})
