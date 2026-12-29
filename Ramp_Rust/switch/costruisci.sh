#!/bin/bash
# Si lancia dentro il contenitore (vedi ../costruisci-switch.ps1): costruisci.sh switch | linux
# Da ramp.wasm a C con wasm2c, poi C e main.c con il compilatore della Switch (o di Linux, per le prove).
set -e
cosa=${1:-switch}; qui=$(dirname "$(realpath "$0")"); casa=$(dirname "$qui"); tutto=${LAVORO:-/lavoro}
gen=$tutto/gen; lavoro=$tutto/$cosa; mkdir -p "$gen" "$lavoro"
wasm=$casa/target/switch/wasm32-unknown-unknown/release/ramp.wasm
if ! cmp -s "$wasm" "$gen/ramp.wasm" || ! cmp -s "$qui/dividi.awk" "$gen/dividi.awk"; then
	wasm2c "$wasm" -n ramp -o "$gen/ramp.c"
	awk -v dir="$gen" -v parti=9 -f "$qui/dividi.awk" "$gen/ramp.c"
	cp "$qui/dividi.awk" "$wasm" /usr/include/wasm-rt.h "$gen/"
fi
def="-DWASM_RT_MEMCHECK_SIGNAL_HANDLER=1 -DWASM_RT_SKIP_SIGNAL_RECOVERY=1 -I$gen -O2 -fno-strict-aliasing -ffp-contract=off -fno-math-errno -w"
if [ "$cosa" = switch ]; then
	source /opt/devkitpro/switchvars.sh
	export PATH=$DEVKITPRO/devkitA64/bin:$DEVKITPRO/tools/bin:$PORTLIBS_PREFIX/bin:$DEVKITPRO/portlibs/tools/bin:$PATH
	CC=aarch64-none-elf-gcc; pc=aarch64-none-elf-pkg-config; arco="-march=armv8-a+crc+crypto -mtune=cortex-a57 -mtp=soft -fPIE"
	opz="$def $arco -ffunction-sections -fdata-sections -D__SWITCH__ -I$DEVKITPRO/libnx/include $($pc --cflags sdl2 SDL2_mixer)"
else
	CC=gcc; opz="$def $(pkg-config --cflags sdl2 SDL2_mixer)"
fi
[ "$(cat "$lavoro/opzioni" 2>/dev/null)" = "$opz" ] || echo "$opz" > "$lavoro/opzioni"
# si ricompila solo quello che è cambiato
fa() { o=$lavoro/$(basename "$1" .c).o; [ "$o" -nt "$1" ] && [ "$o" -nt "$lavoro/opzioni" ] || $CC $opz -c "$1" -o "$o"; }
export -f fa; export lavoro CC opz
printf '%s\n' "$gen"/parte*.c "$qui/main.c" | xargs -P "${INSIEME:-6}" -I{} bash -c 'fa {}'
# i file che finiscono dentro Ramp.nro: i suoni e la pagina web per il telefono
r=$lavoro/romfs; mkdir -p "$r/snd" "$r/web/snd"
cp "$casa"/assets/snd/*.ogg "$r/snd/"; cp "$casa"/web/snd/*.mp3 "$r/web/snd/"; cp "$casa"/web/{index.html,ramp.js,gl.js} "$r/web/"
cp "$casa/web/ramp.wasm.gz" "$r/web/ramp.wasm"; cp "$casa/assets/tex/Logo.png" "$r/web/logo.png"; cp "$casa/assets/tex/Icon.png" "$r/web/icon.png"
cd "$lavoro"
if [ "$cosa" = switch ]; then
	$CC -specs=$DEVKITPRO/libnx/switch.specs $arco -Wl,--gc-sections -s ./*.o -o ramp.elf $($pc --libs SDL2_mixer sdl2 glesv2 egl) -lnx
	nacptool --create "Ramp!" "One-Man Games" "${VERSIONE:-1.0}" ramp.nacp
	elf2nro ramp.elf Ramp.nro --icon="$qui/icona.jpg" --nacp=ramp.nacp --romfsdir="$r"
	mkdir -p "$casa/Build"; cp Ramp.nro "$casa/Build/"; ls -l "$casa/Build/Ramp.nro"
else
	$CC ./*.o -o ramp $(pkg-config --libs sdl2 SDL2_mixer) -lGLESv2 -lm; ls -l ramp
fi
