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

local current
local opened

local function address(window)
    return "address:" .. window.address
end

-- a config reload forgets which one is open
for _, window in ipairs(hl.get_windows()) do
    if overlays[window.initial_title] then
        current = window.address
    end
end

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

-- an app can open while the launcher still fades out, and Hyprland won't focus it then
hl.on("window.open", function(window)
    if current and not overlays[window.initial_title] then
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
    local target = opened
    opened = nil
    if target then
        -- after Hyprland picks its own window to focus
        hl.timer(function()
            hl.dispatch(hl.dsp.focus({ window = "address:" .. target }))
        end, { timeout = 1, type = "oneshot" })
    end
end)

-- Super + F and Super + V would shrink it
hl.on("window.fullscreen", function(window)
    if window.address == current and window.fullscreen ~= FULLSCREEN then
        hl.dispatch(hl.dsp.window.fullscreen({ mode = "fullscreen", action = "set", window = address(window) }))
    end
end)
