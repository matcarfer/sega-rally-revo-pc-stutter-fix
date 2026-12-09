-- Optional, Hyprland (Lua config, e.g. Omarchy): append to ~/.config/hypr/hyprland.lua.
-- Floats and centres the Wine virtual desktop. Written for a scale-2 display with
-- xwayland:force_zero_scaling = true (960x540 logical = 1920x1080 real pixels).
-- The size must match the resolution setup.sh chose (SRR_RES, default the monitor's) divided by
-- the scale: e.g. scale 1 at 1920x1080 -> { 1920, 1080 }; an Intel HD 4400 at 1024x576 -> { 1024, 576 }.
o.window({ class = "^explorer\\.exe$", title = "^Wine Desktop$" }, { float = true, center = true, size = { 960, 540 } })
