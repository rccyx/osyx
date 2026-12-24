-- The layout picked in the OSyx installer comes first, the other one is on Super + Space.
local function system_keyboard()
    local file = io.open("/etc/default/keyboard", "r")
    if not file then
        return "", ""
    end
    local text = file:read("*a")
    file:close()
    local layout = text:match('XKBLAYOUT="?([%w_]*)') or ""
    local variant = text:match('XKBVARIANT="?([%w_-]*)') or ""
    return layout, variant
end

local layout, variant = system_keyboard()
local french = layout == "fr"
if layout ~= "fr" and layout ~= "us" then
    variant = ""
end

hl.config({
    input = {
        kb_layout = french and "fr,us" or "us,fr",
        kb_variant = variant .. ",",
        kb_options = "grp:win_space_toggle",
        resolve_binds_by_sym = true,
        numlock_by_default = true,
        repeat_rate = 40,
        repeat_delay = 250,
        follow_mouse = 1,
        sensitivity = 0,

        touchpad = {
            natural_scroll = true,
            tap_to_click = true,
        },
    },
})

local load_user_config = __require("user_config")
load_user_config("input")
