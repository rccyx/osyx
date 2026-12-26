hl.on("hyprland.start", function()
    hl.exec_cmd("swww-daemon")
    hl.exec_cmd("hyprsunset")
    hl.exec_cmd("mako")
end)

local load_user_config = __require("user_config")
load_user_config("startup")
