local theme = __require("theme")

hl.config({
    general = {
        gaps_in = 6,
        gaps_out = 18,
        border_size = 2,
        col = {
            inactive_border = theme.inactive_border,
            active_border = theme.active_border,
        },
        resize_on_border = true,
        layout = "dwindle",
        allow_tearing = false,
    },

    decoration = {
        rounding = 12,
        active_opacity = 1.0,
        inactive_opacity = 0.90,

        blur = {
            enabled = true,
            size = 6,
            passes = 2,
        },
    },

    animations = { enabled = true },

    dwindle = { preserve_split = true },

    -- no popup asking for donations, and none after an update
    ecosystem = { no_donation_nag = true, no_update_news = true },
})

hl.curve("ease", {
    type = "bezier",
    points = {
        { 0.2, 0.9 },
        { 0.2, 1.0 },
    },
})

hl.animation({ leaf = "windows", enabled = true, speed = 5, bezier = "ease", style = "slide" })
hl.animation({ leaf = "border", enabled = true, speed = 10, bezier = "ease" })
hl.animation({ leaf = "fade", enabled = true, speed = 5, bezier = "ease" })
-- The blur behind warden comes and goes as fast as every OSyx window, 240 and 180 ms.
-- The numbers are in apps/packages/design/tokens.toml
hl.animation({ leaf = "fadeLayersIn", enabled = true, speed = 2.4, bezier = "ease" })
hl.animation({ leaf = "fadeLayersOut", enabled = true, speed = 1.8, bezier = "ease" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 5, bezier = "ease", style = "slide" })
