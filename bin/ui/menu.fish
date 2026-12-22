#!/bin/fish

argparse -- $argv

set this_script (status -f | xargs basename)
if test -n "$(pgrep --exact $this_script --ignore-ancestors)"
  exit 1
end

for file in (find /usr/share/applications "$HOME/.local/share/flatpak/exports/share/applications/" -name "*.desktop")
  cat "$file" \
  | dasel -i ini -o json \
  | jq -r '
    to_entries[]
    | select(.key | startswith("Desktop Entry"))
    | .value
    | .Name + " " + .Comment' \
  | read name comment

  cat "$file" \
  | dasel -i ini -o json \
  | jq -r --arg name "$name" --arg comment "$comment" '
    to_entries[]
    | select(.key | startswith("Desktop"))
    | .value
    | $name + " — " + .Name + ":::" + $comment + ":::" + .Exec'
end \
| fzf \
  --ignore-case --delimiter=":::" --with-nth="{1}" \
  --preview="echo {2}" --preview-window="up,5,wrap" --preview-wrap-sign="" \
| string replace --regex "^.*:::.*:::(.*)\$" "\$1" \
| string replace --regex "%[fFuU]" "" \
| read user_choice

if test -z "$user_choice"
  exit 1
end

swaymsg exec -- pw-play ~/Media/ui_press.wav
swaymsg exec -- $user_choice
