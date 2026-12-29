# Gli strumenti per costruire Ramp.nro: devkitPro (devkitA64, libnx, SDL2, Mesa) e wasm2c.
# gcc, SDL2 per Linux, Mesa e Xvfb servono a provare la stessa versione senza la console: vedi prova.sh.
FROM devkitpro/devkita64:20260219
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends gcc libc6-dev wabt libsdl2-dev libsdl2-mixer-dev xvfb xauth libgl1-mesa-dri libgles-dev libegl-dev >/dev/null && rm -rf /var/lib/apt/lists/*
