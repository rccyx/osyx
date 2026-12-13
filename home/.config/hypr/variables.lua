-- Shared values
local home = os.getenv("HOME")
local config_home = os.getenv("XDG_CONFIG_HOME")
if not config_home or config_home == "" then
    config_home = home .. "/.config"
end

return {
    config_home = config_home,
    mod = "SUPER",
    term = "kitty",
}
