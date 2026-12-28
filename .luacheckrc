std = "max"
max_line_length = false
codes = true
ignore = { "61" }

files["provisioning/editor/neovim/home/.config/nvim"].globals = { "vim" }
files["cmd/vlt/src/editor"].globals = { "vim" }
files["provisioning/desktop/hyprland/home/.config/hypr"].read_globals = { "hl", "__require" }
files["home/.config/osyx/hypr"].read_globals = { "hl", "__require" }