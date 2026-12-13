std = "max"
max_line_length = false
codes = true
ignore = { "61" }

files["home/.config/nvim"].globals = { "vim", "ForceTransparent" }
files["home/.config/hypr"].read_globals = { "hl", "__require" }
files["home/.config/osyx/hypr"].read_globals = { "hl", "__require" }
