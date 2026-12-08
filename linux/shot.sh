#!/bin/bash
# Screenshot of the game window (Wine virtual desktop) on Hyprland.
g=$(hyprctl clients -j | jq -r '.[] | select(.class=="explorer.exe") | "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' | head -1)
grim -g "$g" "${1:-/tmp/srr.png}"
