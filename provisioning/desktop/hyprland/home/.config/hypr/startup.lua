hl.on("hyprland.start", function()
    hl.exec_cmd("awww-daemon")
    hl.exec_cmd("hyprsunset")
    -- systemd restarts them after a crash. an old login's crashes would block it, so
    -- those get cleared first
    hl.exec_cmd("systemctl --user import-environment WAYLAND_DISPLAY HYPRLAND_INSTANCE_SIGNATURE && systemctl --user reset-failed warden herald; systemctl --user restart warden herald")
end)

local load_user_config = __require("user_config")
load_user_config("startup")
