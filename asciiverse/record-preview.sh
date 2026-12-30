#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/second-reality.cast
# (hub/RECORDING.md): the ships and the blast, then by the parts' numbers the
# lens, the rotozoomer, the plasma cube and the city. 20 pictures a second and
# no sound. Needs asciinema 3.
#   asciiverse/record-preview.sh target/release/second-reality [out.cast]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "${2:-$here/second-reality.cast}")
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/second-reality" && cp "$here/drive.py" "$home/"
cd "$home"  # nothing in the recording names a local path
HOME="$home" PATH="$home/bin:$PATH" USER=player LOGNAME=player \
TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 \
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Second Reality" \
  --command "python3 -I drive.py '16.6:9\r,31:10\r,42:12\r,49:17\r,59:q' -- second-reality --no-sound --fps 20 --part 2" \
  "$home/raw.cast"
# up to where the program gives the screen back, so that it ends on the show
grep -v '1049l' "$home/raw.cast" > "$out"
