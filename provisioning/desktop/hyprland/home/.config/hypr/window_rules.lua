-- fullscreen overlays, QML does their animations
hl.window_rule({
    name = "powyx-overlay",
    match = { initial_title = "^powyx$" },
    float = true,
    fullscreen = true,
    no_anim = true,
})

hl.window_rule({
    name = "ctrlyx-overlay",
    match = { initial_title = "^ctrlyx$" },
    float = true,
    fullscreen = true,
    no_anim = true,
})


hl.window_rule({
    name = "clipb-overlay",
    match = { initial_title = "^clipb$" },
    float = true,
    fullscreen = true,
    no_anim = true,
})

hl.window_rule({
    name = "launcher-overlay",
    match = { initial_title = "^launcher$" },
    float = true,
    fullscreen = true,
    no_anim = true,
})

hl.window_rule({
    name = "terminal-opacity",
    match = { class = "^(Alacritty|kitty)$" },
    opacity = "0.97",
})

hl.window_rule({
    name = "suppress-maximize-events",
    match = { class = ".*" },
    suppress_event = "maximize",
})

hl.window_rule({
    name = "focus-app-opacity",
    match = { class = "^(firefox|cursor|obsidian|code|codium)$" },
    opacity = "0.9 override 0.9 override",
})
