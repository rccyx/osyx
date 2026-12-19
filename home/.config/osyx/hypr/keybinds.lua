hl.bind("ALT + S", hl.dsp.exec_cmd("spotify"))
hl.bind("ALT + C", hl.dsp.exec_cmd("Cap"))
hl.bind("ALT + V", hl.dsp.exec_cmd([["${XDG_CONFIG_HOME:-$HOME/.config}/osyx/bin/vocaster"]]))

-- My keyboard sends these keys with Fn Lock enabled.
hl.bind("XF86Launch2", hl.dsp.exec_cmd([["$HOME/.local/bin/shot" full]]), {
    dont_inhibit = true,
    transparent = true,
})
hl.bind("F1", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), {
    locked = true,
})
hl.bind("F2", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"), {
    locked = true,
    repeating = true,
})
hl.bind("F3", hl.dsp.exec_cmd("wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 5%+"), {
    locked = true,
    repeating = true,
})
hl.bind("F6", hl.dsp.exec_cmd("brightnessctl set 5%-"), {
    locked = true,
    repeating = true,
})
hl.bind("F7", hl.dsp.exec_cmd("brightnessctl set +5%"), {
    locked = true,
    repeating = true,
})
