#!/bin/fish

argparse -- $argv

set this_script_dir (status --current-filename | xargs dirname)

rm status_bar.pipe
mkfifo status_bar.pipe
$this_script_dir/acpi_watcher.fish &
$this_script_dir/audio_watcher.fish &
$this_script_dir/battery_watcher.fish &
$this_script_dir/brightness_watcher.fish &
$this_script_dir/clock_watcher.fish &
process_watcher &
thermal_watcher &

while true
  read command args < status_bar.pipe
  
  switch $command
    case battery
      set battery_status $args
    case sound
      set sound_status $args
    case brightness
      set brightness_status $args
    case clock
      set clock_status $args
    case process
      set process_status $args
    case thermal
      set thermal_status $args
    case ''
      echo "Skipping empty line..." >&2
      continue
    case '*'
      echo "Invalid command '$command'" >&2
      continue
  end
  
  echo "Processing '$command $args'" >&2
  printf "%s %s %s %s %s %s\n" \
    "$process_status" \
    "$thermal_status" \
    "$battery_status" \
    "$sound_status" \
    "$brightness_status" \
    "$clock_status"
end
