hl.on("hyprland.start", function()
    hl.exec_cmd("clipyx daemon") -- records clipboard history in the background
    hl.exec_cmd("swww-daemon") -- restores and displays the session wallpaper
    hl.exec_cmd("hyprsunset") -- adjusts display color temperature to reduce blue light
    hl.exec_cmd("mako") -- displays desktop notifications, including battery and heat alerts
end)

local load_user_config = __require("user_config")
load_user_config("startup")
