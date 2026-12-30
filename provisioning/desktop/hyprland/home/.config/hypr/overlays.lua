-- fullscreen overlays, QML does their animations. 
-- only one is open at a time, and
-- it stays fullscreen until it closes
local titles = { "launcher", "power-menu", "ctrlyx", "clipb" }
local FULLSCREEN = 2

local overlays = {}
for _, title in ipairs(titles) do
    overlays[title] = true
    hl.window_rule({
        name = title .. "-overlay",
        match = { initial_title = "^" .. title .. "$" },
        float = true,
        fullscreen = true,
        no_anim = true,
    })
end

-- the wallpaper stays sharp behind it, the launcher only makes it darker
hl.window_rule({
    name = "launcher-sharp",
    match = { initial_title = "^launcher$" },
    no_blur = true,
})

-- warden isn't a window, it's a layer above all of them, even a fullscreen film
hl.layer_rule({
    name = "warden",
    match = { namespace = "^warden$" },
    no_anim = true,
})

-- the shade under it, the screen goes soft while warden waits. it's apart from
-- warden so the glowing fingerprint never moves it. Hyprland draws a higher order
-- first
hl.layer_rule({
    name = "warden-veil",
    match = { namespace = "^warden-veil$" },
    blur = true,
    animation = "fade",
    order = 1,
})

-- the only shortcuts while warden is up, so the launcher, the clipboard and the
-- rest can't open under it. volume, brightness and the lock screen work everywhere.
-- Super + Q kills warden if it ever hangs, systemd brings it back. warden-gpg is
-- the same box for GPG, GPG starts it again the next time it needs a password
hl.define_submap("warden", function()
    hl.bind(__require("variables").mod .. " + Q", hl.dsp.exec_cmd("pkill -9 -x 'warden|warden-gpg'"))
end)

local function only_warden(on)
    hl.dispatch(hl.dsp.submap(on and "warden" or "reset"))
end

local current
local opened

local function address(window)
    return "address:" .. window.address
end

-- after Hyprland picks its own window to focus
local function focus(target)
    hl.timer(function()
        hl.dispatch(hl.dsp.focus({ window = "address:" .. target }))
    end, { timeout = 1, type = "oneshot" })
end

-- a config reload forgets which one is open
local asking = #hl.get_layers({ namespace = "warden" }) > 0
for _, window in ipairs(hl.get_windows()) do
    if overlays[window.initial_title] then
        current = window.address
    end
end

-- or that warden closed while it reloaded
hl.timer(function()
    only_warden(asking)
end, { timeout = 1, type = "oneshot" })

-- early is before it goes fullscreen, a workspace only fits one fullscreen window
hl.on("window.open_early", function(window)
    if not overlays[window.initial_title] then
        return
    end
    current = window.address
    opened = nil
    for _, other in ipairs(hl.get_windows()) do
        if overlays[other.initial_title] and other.address ~= current then
            hl.dispatch(hl.dsp.window.close({ window = address(other) }))
        end
    end
end)

-- an app can open while the launcher or warden still fades out, and Hyprland won't
-- focus it then
hl.on("window.open", function(window)
    if (current or asking) and not overlays[window.initial_title] then
        opened = window.address
    end
end)

hl.on("window.close", function(window)
    if window.address == opened then
        opened = nil
    end
    if window.address ~= current then
        return
    end
    current = nil
    -- warden keeps the keyboard until it closes
    if opened and not asking then
        focus(opened)
        opened = nil
    end
end)

hl.on("layer.opened", function(layer)
    if layer.namespace == "warden" then
        asking = true
        only_warden(true)
    end
end)

-- no window gets the keyboard while warden is up, so the launcher has to get it now
hl.on("layer.closed", function(layer)
    if layer.namespace ~= "warden" then
        return
    end
    asking = false
    only_warden(false)
    if current then
        focus(current)
    elseif opened then
        focus(opened)
        opened = nil
    end
end)

-- Super + F and Super + V would shrink it
hl.on("window.fullscreen", function(window)
    if window.address == current and window.fullscreen ~= FULLSCREEN then
        hl.dispatch(hl.dsp.window.fullscreen({ mode = "fullscreen", action = "set", window = address(window) }))
    end
end)
