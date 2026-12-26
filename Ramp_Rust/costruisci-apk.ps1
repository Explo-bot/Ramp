# Costruisce l'APK per Fire TV e Android TV, senza Gradle né Android Studio. Prima serve `costruisci.ps1`: la versione
# web, che finisce chiusa anche qui dentro, la prepara lui.
# Servono Rust con:  rustup target add armv7-linux-androideabi aarch64-linux-android
# e, dentro la cartella $Strumenti, gli archivi per Windows estratti e rinominati così:
#   jdk          JDK 17
#   build-tools  Android SDK build-tools 35.0.1
#   platform     Android SDK platform 35 (contiene android.jar)
#   android-ndk-r28c
param([string]$Strumenti = "$env:USERPROFILE\android-ramp")
$ErrorActionPreference = 'Stop'
$qui = "$PSScriptRoot\android"
$fuori = "$PSScriptRoot\target\apk"
$jdk = "$Strumenti\jdk"
$bt = "$Strumenti\build-tools"
$jar = "$Strumenti\platform\android.jar"
$ndk = "$Strumenti\android-ndk-r28c\toolchains\llvm\prebuilt\windows-x86_64\bin"
foreach ($f in $jdk, $bt, $jar, $ndk) { if (-not (Test-Path $f)) { throw "Manca $f" } }
function Test-Esito($cosa) { if ($LASTEXITCODE) { throw "Errore: $cosa" } }
$env:JAVA_HOME = $jdk
if (Test-Path $fuori) { Remove-Item -Recurse -Force $fuori }
New-Item -ItemType Directory -Force "$fuori\lib\armeabi-v7a", "$fuori\lib\arm64-v8a", "$fuori\gen", "$fuori\classi" | Out-Null

# --- libreria della finestra: una copia con tre ritocchi, perché su Android chiede OpenGL ES 2 e il gioco usa il 3
cargo fetch --manifest-path "$PSScriptRoot\Cargo.toml"
Test-Esito 'librerie'
$casa = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$originale = Get-Item "$casa\registry\src\*\miniquad-0.4.11" | Select-Object -First 1
$copia = "$PSScriptRoot\target\miniquad"
if (Test-Path $copia) { Remove-Item -Recurse -Force $copia }
Copy-Item -Recurse $originale $copia
function Edit-Punto($file, $da, $a) {
	$t = [IO.File]::ReadAllText($file)
	if ($t.Split($da).Count -ne 2) { throw "Punto da ritoccare non trovato in $file : $da" }
	[IO.File]::WriteAllText($file, $t.Replace($da, $a))
}
$egl = "$copia\src\native\egl.rs"
Edit-Punto $egl 'EGL_CONTEXT_CLIENT_VERSION, 2,' 'EGL_CONTEXT_CLIENT_VERSION, 3,'
Edit-Punto $egl 'EGL_DEPTH_SIZE, 16,' 'EGL_DEPTH_SIZE, 24,'
Edit-Punto $egl '&& d == 16' '&& d >= 24'
Edit-Punto $egl 'assert!(cfg_count > 0);' 'if cfg_count == 0 && sample_count > 1 { return create_egl_context(egl, null_mut(), alpha, 0); } assert!(cfg_count > 0);'
Edit-Punto "$copia\src\graphics\gl.rs" 'TextureFormat::Depth => (GL_DEPTH_COMPONENT, GL_DEPTH_COMPONENT, GL_UNSIGNED_SHORT)' 'TextureFormat::Depth => (GL_DEPTH_COMPONENT16, GL_DEPTH_COMPONENT, GL_UNSIGNED_SHORT)'

# --- il gioco, per i televisori a 32 e a 64 bit
$unione = [string][char]0x1f
$da = $env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $PSScriptRoot, $PSScriptRoot.Replace('\', '/')
$a = '~', '~', 'ramp', 'ramp'
$env:CARGO_ENCODED_RUSTFLAGS = (@('-Awarnings') + (0..3 | ForEach-Object { "--remap-path-prefix=$($da[$_])=$($a[$_])" })) -join $unione
$env:CARGO_TARGET_DIR = "$PSScriptRoot\target"
$env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = "$ndk\armv7a-linux-androideabi22-clang.cmd"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$ndk\aarch64-linux-android22-clang.cmd"
try {
	cargo build --release --manifest-path "$qui\Cargo.toml" --config "patch.crates-io.miniquad.path='$($copia.Replace('\', '/'))'" --target armv7-linux-androideabi --target aarch64-linux-android
	Test-Esito 'libreria del gioco'
} finally { Remove-Item Env:CARGO_ENCODED_RUSTFLAGS, Env:CARGO_TARGET_DIR }
Copy-Item "$PSScriptRoot\target\armv7-linux-androideabi\release\libramp.so" "$fuori\lib\armeabi-v7a\"
Copy-Item "$PSScriptRoot\target\aarch64-linux-android\release\libramp.so" "$fuori\lib\arm64-v8a\"

# --- risorse, Java e pacchetto
& "$bt\aapt2.exe" compile --dir "$qui\res" -o "$fuori\res.zip"; Test-Esito 'immagini'
& "$bt\aapt2.exe" link -o "$fuori\base.apk" -I $jar --manifest "$qui\AndroidManifest.xml" --java "$fuori\gen" "$fuori\res.zip"; Test-Esito 'manifesto'
$sorgenti = Get-ChildItem -Recurse "$qui\java", "$fuori\gen" -Filter *.java | ForEach-Object FullName
& "$jdk\bin\javac.exe" -nowarn -Xlint:-options -encoding UTF-8 -source 8 -target 8 -bootclasspath $jar -d "$fuori\classi" $sorgenti; Test-Esito 'Java'
$classi = Get-ChildItem -Recurse "$fuori\classi" -Filter *.class | ForEach-Object FullName
& "$jdk\bin\java.exe" -cp "$bt\lib\d8.jar" com.android.tools.r8.D8 --release --min-api 22 --lib $jar --output $fuori $classi; Test-Esito 'd8'
Push-Location $fuori
try { & "$jdk\bin\jar.exe" --update --file base.apk --no-manifest classes.dex lib; Test-Esito 'pacchetto' } finally { Pop-Location }
& "$bt\zipalign.exe" -f 4 "$fuori\base.apk" "$fuori\allineato.apk"; Test-Esito 'zipalign'

# --- firma: la chiave di prova di Android, che ognuno ha sul proprio computer e non va pubblicata
$chiave = "$env:USERPROFILE\.android\debug.keystore"
if (-not (Test-Path $chiave)) {
	New-Item -ItemType Directory -Force (Split-Path $chiave) | Out-Null
	& "$jdk\bin\keytool.exe" -genkeypair -keystore $chiave -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname 'CN=Android Debug,O=Android,C=US'
	Test-Esito 'chiave'
}
New-Item -ItemType Directory -Force "$PSScriptRoot\Build" | Out-Null
$apk = "$PSScriptRoot\Build\Ramp-FireTV.apk"
& "$jdk\bin\java.exe" -jar "$bt\lib\apksigner.jar" sign --ks $chiave --ks-pass pass:android --ks-key-alias androiddebugkey --out $apk "$fuori\allineato.apk"; Test-Esito 'firma'
if (Test-Path "$apk.idsig") { Remove-Item "$apk.idsig" }
& "$jdk\bin\java.exe" -jar "$bt\lib\apksigner.jar" verify --min-sdk-version 22 $apk; Test-Esito 'controllo della firma'
Get-Item $apk | Select-Object Name, Length
