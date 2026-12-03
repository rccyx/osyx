-- Shared values
local home = os.getenv("HOME")
local config_home = os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")

return {
    home = home,
    config_home = config_home,
    mod = "SUPER",
    term = "kitty",
    screenshot_dir = home .. "/Pictures/Screenshots",
}
