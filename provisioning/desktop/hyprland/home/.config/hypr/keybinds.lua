local variables = __require("variables")
local mod = variables.mod

hl.bind("ALT + R", hl.dsp.exec_cmd("flavors rotate"))

local shot_full = [["$HOME/.local/bin/shot" full]]
local shot_region = [["$HOME/.local/bin/shot" region]]
local capture_options = { dont_inhibit = true, transparent = true }

local function bind_everywhere()
    hl.bind("F9", hl.dsp.exec_cmd(shot_full), capture_options)
    hl.bind("F10", hl.dsp.exec_cmd(shot_region), capture_options)
    hl.bind("Print", hl.dsp.exec_cmd(shot_region), capture_options)
    hl.bind("Sys_Req", hl.dsp.exec_cmd(shot_region), capture_options)
    hl.bind(mod .. " + SHIFT + S", hl.dsp.exec_cmd(shot_region), capture_options)
    hl.bind("ALT + N", hl.dsp.exec_cmd("busctl --user call org.freedesktop.Notifications /org/osyx/Herald org.osyx.Herald ToggleCenter")) -- notifications
    hl.bind("ALT + W", hl.dsp.exec_cmd("asryx")) -- speech to text
end

bind_everywhere()

-- the only shortcuts while the notification center is open, so nothing moves behind
-- it. volume, brightness and the lock screen work everywhere. Super + Q kills it if it
-- ever hangs, herald opens it again
hl.define_submap("notifications", function()
    bind_everywhere()
    hl.bind(mod .. " + Q", hl.dsp.exec_cmd("pkill -9 -x notifications"))
end)

hl.bind("ALT + C", hl.dsp.exec_cmd("clipb-hud")) -- clipboard
hl.bind("ALT + M", hl.dsp.exec_cmd("ctrlyx")) -- control center
hl.bind("ALT + P", hl.dsp.exec_cmd("power-menu")) -- power menu
hl.bind("ALT + L", hl.dsp.exec_cmd("hyprlock"), { submap_universal = true }) -- good lock
hl.bind("ALT + A", hl.dsp.exec_cmd("launcher")) -- apps launcher
hl.bind("ALT + F", hl.dsp.exec_cmd("nautilus --new-window")) -- files
hl.bind("ALT + Return", hl.dsp.exec_cmd(variables.term)) -- terminal (kitty)

hl.bind(mod .. " + Q", hl.dsp.window.close()) -- quit
hl.bind(mod .. " + F", hl.dsp.window.fullscreen({ mode = "maximized", action = "toggle" })) -- full screen
hl.bind(mod .. " + V", hl.dsp.window.float({ action = "toggle" })) -- idk what this does, but it's cool
hl.bind(mod .. " + P", hl.dsp.window.pseudo({ action = "toggle" })) -- compact and float
hl.bind(mod .. " + S", hl.dsp.layout("togglesplit")) -- split on sides

local directions = {
    left = "l",
    right = "r",
    up = "u",
    down = "d",
}

for key, direction in pairs(directions) do
    hl.bind(mod .. " + " .. key, hl.dsp.focus({ direction = direction }))

    hl.bind(mod .. " + SHIFT + " .. key, hl.dsp.window.move({ direction = direction }))
end

hl.bind("CTRL + ALT + left", hl.dsp.focus({ workspace = "r-1" }))
hl.bind("CTRL + ALT + right", hl.dsp.focus({ workspace = "r+1" }))

hl.bind("ALT + TAB", hl.dsp.window.cycle_next())

hl.bind("ALT + SHIFT + TAB", hl.dsp.window.cycle_next({ next = false }))

-- keycodes, because the number row types symbols on a French layout
for workspace = 1, 10 do
    local key = "code:" .. (workspace + 9)
    hl.bind(mod .. " + " .. key, hl.dsp.focus({ workspace = workspace }))
    hl.bind(mod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = workspace }))
end

-- mute doesn't repeat, holding it would flip it on and off
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), { locked = true, repeating = false, submap_universal = true })
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), { locked = true, repeating = true, submap_universal = true })
hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true, submap_universal = true })
hl.bind("XF86AudioMicMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"), { locked = true, repeating = false, submap_universal = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl set 5%-"), { locked = true, repeating = true, submap_universal = true })
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl set +5%"), { locked = true, repeating = true, submap_universal = true })

hl.bind(mod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })

hl.bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

local load_user_config = __require("user_config")
load_user_config("keybinds")
