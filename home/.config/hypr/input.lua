hl.config({
    input = {
        kb_layout = "us,fr",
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
