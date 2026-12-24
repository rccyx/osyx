-- Your own shortcuts go here. They load after the shared ones.
-- hl.bind("ALT + S", hl.dsp.exec_cmd("spotify"))

-- Sound and brightness on the function keys, for keyboards that send plain F1 to F12.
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
