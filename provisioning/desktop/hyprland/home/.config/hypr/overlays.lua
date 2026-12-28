-- fullscreen overlays, QML does their animations. only one is open at a time, and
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
    for _, other in ipairs(hl.get_windows()) do
        if overlays[other.initial_title] and other.address ~= current then
            hl.dispatch(hl.dsp.window.close({ window = address(other) }))
        end
    end
end)

hl.on("window.close", function(window)
    if window.address == current then
        current = nil
    end
end)

-- Super + F and Super + V would shrink it
hl.on("window.fullscreen", function(window)
    if window.address == current and window.fullscreen ~= FULLSCREEN then
        hl.dispatch(hl.dsp.window.fullscreen({ mode = "fullscreen", action = "set", window = address(window) }))
    end
end)
