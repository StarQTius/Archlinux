#!/bin/fish

argparse -- $argv
  
while true
  set date (date +'%A %e %B %Y - %H:%M')
  printf "clock %s \n" $date > status_bar.pipe
  
  set elapsed_seconds (date +'%S')
  set seconds_to_sleep (math "60 - $elapsed_seconds")
  sleep $seconds_to_sleep
end
