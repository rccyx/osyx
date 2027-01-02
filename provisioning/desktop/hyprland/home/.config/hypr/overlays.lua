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

-- No notification shows over anything fullscreen: the launcher, the power menu, any
-- control center, a film or a game. Hyprland already hides the ones that were there
-- first, this is for new ones. They come back when it closes, if their time isn't up
hl.config({
    layers = { allow_new_top_layers_over_existing_fullscreen = false },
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

-- popups and the center are layers too, QML moves them
hl.layer_rule({
    name = "notifications",
    match = { namespace = "^notifications$" },
    no_anim = true,
})

-- the whole screen goes soft behind the center, nothing else is in use then
hl.layer_rule({
    name = "notifications-center",
    match = { namespace = "^notifications-center$" },
    blur = true,
    no_anim = true,
})

-- the only shortcuts while warden is up, so the launcher, the clipboard and the
-- rest can't open under it. volume, brightness and the lock screen work everywhere.
-- Super + Q kills warden if it ever hangs, systemd brings it back. warden-gpg is
-- the same box for GPG, GPG starts it again the next time it needs a password
hl.define_submap("warden", function()
    hl.bind(__require("variables").mod .. " + Q", hl.dsp.exec_cmd("pkill -9 -x 'warden|warden-gpg'"))
end)

local current
local current_workspace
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
local reading = #hl.get_layers({ namespace = "notifications-center" }) > 0

-- the shortcuts of whatever is in front, warden wins
local function use_shortcuts()
    hl.dispatch(hl.dsp.submap(asking and "warden" or reading and "notifications" or "reset"))
end

for _, window in ipairs(hl.get_windows()) do
    if overlays[window.initial_title] then
        current = window.address
        current_workspace = window.workspace.id
    end
end

-- or that warden closed while it reloaded
hl.timer(use_shortcuts, { timeout = 1, type = "oneshot" })

-- a workspace only fits one fullscreen window, so an overlay pushes out the one that
-- was there. A tag remembers it, because a flavor switch reloads this file
local function cover(workspace)
    local window = workspace.fullscreen_window
    if not window or overlays[window.initial_title] then
        return
    end
    local mode = window.fullscreen >= FULLSCREEN and "fullscreen" or "maximized"
    hl.dispatch(hl.dsp.window.tag({ tag = "+covered-" .. mode, window = address(window) }))
end

local function uncover(workspace, restore)
    for _, window in ipairs(hl.get_windows()) do
        for _, tag in ipairs(window.tags) do
            local mode = tag:match("^covered%-(%a+)$")
            if mode and window.workspace and window.workspace.id == workspace then
                hl.dispatch(hl.dsp.window.tag({ tag = "-" .. tag, window = address(window) }))
                if restore then
                    hl.dispatch(hl.dsp.window.fullscreen({ mode = mode, action = "set", window = address(window) }))
                end
            end
        end
    end
end

-- the overlay is still fullscreen while it closes, so this waits until it's gone. An
-- app opened from the launcher stays in view
local function uncover_after_close(workspace)
    local app = opened and hl.get_window("address:" .. opened)
    local restore = not (app and app.workspace and app.workspace.id == workspace)
    hl.timer(function()
        uncover(workspace, restore)
    end, { timeout = 1, type = "oneshot" })
end

-- early is before it goes fullscreen
hl.on("window.open_early", function(window)
    if not overlays[window.initial_title] then
        return
    end
    current = window.address
    current_workspace = window.workspace.id
    opened = nil
    cover(window.workspace)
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
    if not overlays[window.initial_title] then
        return
    end
    local workspace = window.workspace.id
    if window.address ~= current then
        -- another overlay took its place, maybe on another workspace
        if workspace ~= current_workspace then
            uncover_after_close(workspace)
        end
        return
    end
    uncover_after_close(workspace)
    current = nil
    current_workspace = nil
    -- warden keeps the keyboard until it closes
    if opened and not asking then
        focus(opened)
        opened = nil
    end
end)

hl.on("layer.opened", function(layer)
    if layer.namespace == "warden" then
        asking = true
        use_shortcuts()
    elseif layer.namespace == "notifications-center" then
        reading = true
        use_shortcuts()
    end
end)

-- no window gets the keyboard while warden is up, so the launcher has to get it now
hl.on("layer.closed", function(layer)
    if layer.namespace == "notifications-center" then
        reading = false
        use_shortcuts()
    end
    if layer.namespace ~= "warden" then
        return
    end
    asking = false
    use_shortcuts()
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
