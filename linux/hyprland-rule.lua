-- Optional, Hyprland Lua config (e.g. Omarchy): append to ~/.config/hypr/hyprland.lua.
-- Floats and centres the Wine virtual desktop. setup.sh prints this line with your size.
-- Size = the game resolution (SRR_RES) divided by your monitor scale, with
-- xwayland:force_zero_scaling = true: e.g. 1920x1080 at scale 2 -> { 960, 540 }.
-- fullscreen.sh switches the monitor to scale 1, so with it use the game resolution as is.
o.window({ class = "^explorer\\.exe$", title = "^Wine Desktop$" }, { float = true, center = true, size = { 1920, 1080 } })
