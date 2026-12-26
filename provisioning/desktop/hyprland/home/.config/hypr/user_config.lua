local variables = __require("variables")
local directory = variables.config_home .. "/osyx/hypr/"

return function(module)
    local path = directory .. module
    -- use require for existing files so Hyprland tracks them for reload
    local file = io.open(path .. ".lua", "r")
    if file then
        file:close()
        require(path)
    end
end
