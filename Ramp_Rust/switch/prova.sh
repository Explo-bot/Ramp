#!/bin/bash
# Prova la versione della Switch senza la console, dentro il contenitore e dopo "costruisci.sh linux".
# prova.sh "2 pad 16;2.2 pad 0;5 foto /tmp/a.ppm;6 fine" — i numeri di pad sono quelli dell'elenco in main.c.
cd "${LAVORO:-/lavoro}/linux"
export SDL_AUDIODRIVER=${SDL_AUDIODRIVER:-dummy} LIBGL_ALWAYS_SOFTWARE=1 RAMP_PROVA=$1
ulimit -s 1024 # sulla console il filo principale ha solo 1 MB
xvfb-run -a -s "-screen 0 1280x720x24" ./ramp
