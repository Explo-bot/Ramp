# Costruisce Ramp! in Rust: prima la versione web, che finisce chiusa dentro il programma, poi il programma.
# Serve Rust (rustup) con:  rustup target add wasm32-unknown-unknown
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
# niente percorsi di questo computer dentro i programmi
$unione = [string][char]0x1f
$nascondi = "-Awarnings$unione--remap-path-prefix=$env:USERPROFILE=~"
$env:CARGO_ENCODED_RUSTFLAGS = $nascondi
cargo build --release --target wasm32-unknown-unknown
if ($LASTEXITCODE) { throw 'Errore nella versione web' }
$da = [IO.File]::OpenRead("$PSScriptRoot\target\wasm32-unknown-unknown\release\ramp.wasm")
$a = [IO.File]::Create("$PSScriptRoot\web\ramp.wasm.gz")
$z = [IO.Compression.GZipStream]::new($a, [IO.Compression.CompressionLevel]::SmallestSize)
$da.CopyTo($z); $z.Dispose(); $da.Dispose()
$env:CARGO_ENCODED_RUSTFLAGS = "$nascondi$unione-Clink-arg=/PDBALTPATH:ramp.pdb"
cargo build --release
if ($LASTEXITCODE) { throw 'Errore nel programma' }
New-Item -ItemType Directory -Force "$PSScriptRoot\Build" | Out-Null
Copy-Item "$PSScriptRoot\target\release\ramp.exe" "$PSScriptRoot\Build\Ramp! Rust.exe" -Force
Get-Item "$PSScriptRoot\Build\*", "$PSScriptRoot\web\ramp.wasm.gz" | Select-Object Name, Length
Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
