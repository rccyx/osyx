-- plays once, at the first login ever
local home = os.getenv("HOME")
local played = home .. "/.local/state/osyx/hello"
local wallpaper = home .. "/.local/share/osyx/theming/flavors/cinnabar/background.jpg"

-- the launcher, four terminals and Chromium
local expected = 6
local check_every = 200
-- one of them may never open
local longest_wait = 15000

local function show(workspace)
    hl.dispatch(hl.dsp.focus({ workspace = workspace }))
end

local function after(milliseconds, action)
    hl.timer(action, { timeout = milliseconds, type = "oneshot" })
end

local function tour()
    after(2000, function() show(1) end)
    after(3500, function() show(3) end)
    after(5000, function()
        show(2)
        hl.exec_cmd('notify-send -t 4000 "Welcome to OSyx"')
    end)
end

local function wait_for_windows()
    local waited = 0
    local timer
    timer = hl.timer(function()
        waited = waited + check_every
        if #hl.get_windows({ mapped = true }) >= expected or waited >= longest_wait then
            timer:set_enabled(false)
            tour()
        end
    end, { timeout = check_every, type = "repeat" })
end

hl.on("hyprland.start", function()
    local file = io.open(played, "r")
    if file then
        file:close()
        return
    end
    -- without this file it would play at every login
    file = io.open(played, "w")
    if not file then
        return
    end
    file:close()

    show(2)
    -- the installer has no desktop to set it on, and swww needs a moment
    hl.exec_cmd("for _ in $(seq 50); do swww query && break; sleep 0.1; done; wallpaper set " .. wallpaper)
    wait_for_windows()
end)
