# Ramp! per Nintendo Switch (homebrew): crea Build\Ramp.nro
# Servono Rust con:  rustup target add wasm32-unknown-unknown   e Docker Desktop acceso.
# Il compilatore della Switch sta in un contenitore: la prima volta si scaricano circa 900 MB.
# Prima va lanciato costruisci.ps1, che prepara la pagina web per il telefono.
# Per provarla senza console:  docker run --rm -v "${PWD}:/w" -v ramp-lavoro:/lavoro ramp-switch bash -c "/w/switch/costruisci.sh linux && /w/switch/prova.sh '9 fine'"
$ErrorActionPreference = 'Stop'
$versione = [regex]::Match([IO.File]::ReadAllText("$PSScriptRoot\android\AndroidManifest.xml"), 'versionName="([^"]+)"').Groups[1].Value
# niente percorsi di questo computer dentro il programma
$env:CARGO_ENCODED_RUSTFLAGS = "-Awarnings$([char]0x1f)--remap-path-prefix=$env:USERPROFILE=~"
cargo build --release --target wasm32-unknown-unknown --features switch --manifest-path "$PSScriptRoot\Cargo.toml" --target-dir "$PSScriptRoot\target\switch"
if ($LASTEXITCODE) { throw 'Errore nel gioco' }
Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
docker build -q -t ramp-switch "$PSScriptRoot\switch"
if ($LASTEXITCODE) { throw 'Errore: Docker è acceso?' }
docker run --rm -e "VERSIONE=$versione" -v "${PSScriptRoot}:/w" -v ramp-lavoro:/lavoro ramp-switch bash /w/switch/costruisci.sh switch
if ($LASTEXITCODE) { throw 'Errore in Ramp.nro' }
Get-Item "$PSScriptRoot\Build\Ramp.nro" | Select-Object Name, Length
