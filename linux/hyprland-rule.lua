-- Optional, Hyprland (Lua config, e.g. Omarchy): append to ~/.config/hypr/hyprland.lua.
-- Floats and centres the Wine virtual desktop. Written for a scale-2 display with
-- xwayland:force_zero_scaling = true (960x540 logical = 1920x1080 real pixels).
-- With scale 1 use size = { 1920, 1080 }.
o.window({ class = "^explorer\\.exe$", title = "^Wine Desktop$" }, { float = true, center = true, size = { 960, 540 } })
