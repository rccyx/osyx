-- apps that open at login, and the workspace each one lands on
local variables = __require("variables")

-- silent keeps the current workspace on screen.
local function start_on(workspace, command)
    hl.exec_cmd(command, {
        workspace = tostring(workspace) .. " silent",
    })
end

-- these hand over to another process, so Hyprland can only tell them by window class
local placed = {
    {
        class = "chromium",
        workspace = 2,
        command = "chromium --no-first-run --no-default-browser-check --new-window",
    },
    { class = "code", workspace = 4, command = "code" },
    {
        class = "brave-youtube.com__-default",
        workspace = 9,
        command = "brave-browser --no-first-run --no-default-browser-check --app=https://youtube.com",
    },
}

for _, app in ipairs(placed) do
    app.rule = hl.window_rule({
        name = "startup-" .. app.workspace,
        match = { class = "(?i)^" .. app.class .. "$" },
        workspace = app.workspace .. " silent",
    })
    -- off until login, so a reload doesn't move anything.
    app.rule:set_enabled(false)
end

-- the first window has landed, later ones open on the current workspace
hl.on("window.open", function(window)
    if window == nil then
        return
    end
    local class = string.lower(window.class or window.initial_class or "")
    for _, app in ipairs(placed) do
        if class == app.class and app.rule:is_enabled() then
            app.rule:set_enabled(false)
        end
    end
end)

-- only fires at login, a reload doesn't reopen everything
hl.on("hyprland.start", function()
    start_on(1, "obsidian")
    for _ = 1, 3 do
        start_on(3, variables.term)
    end
    for _, app in ipairs(placed) do
        app.rule:set_enabled(true)
        hl.exec_cmd(app.command)
    end
    hl.exec_cmd("pavucontrol --hide-window --start-hidden")
    hl.exec_cmd("blueman-applet")
end)
