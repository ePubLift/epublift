#!/bin/sh
# Render the Store package's icons from assets/logo.svg (needs resvg; see
# assets/README.md). Run from the repository root after a change to the logo.
set -eu
out=epublift-gui/windows/Assets
mkdir -p "$out"
rm -f "$out"/*.png
r() { resvg -w "$1" -h "$1" "$2" "$out/$3.png"; }
logo=assets/logo.svg
for s in 100:50 200:100 400:200; do r "${s#*:}" $logo "StoreLogo.scale-${s%:*}"; done
for s in 100:44 200:88 400:176; do r "${s#*:}" $logo "Square44x44Logo.scale-${s%:*}"; done
for s in 100:150 200:300 400:600; do r "${s#*:}" $logo "Square150x150Logo.scale-${s%:*}"; done
# The taskbar, the Start list and Explorer; unplated: no coloured square
# behind the icon, in the dark and in the light theme.
for s in 16 20 24 32 40 48 64 256; do
  r $s $logo "Square44x44Logo.targetsize-$s"
  for f in altform-unplated altform-lightunplated; do
    cp "$out/Square44x44Logo.targetsize-$s.png" "$out/Square44x44Logo.targetsize-${s}_$f.png"
  done
done
