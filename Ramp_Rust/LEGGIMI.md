# Ramp! in Rust

Lo stesso gioco della versione 3D (`Ramp_3D`), senza Unity: un solo programma in Rust, che diventa l'exe per
Windows, il WebAssembly per il browser e l'APK per Amazon Fire TV.

- **Giocare**: `Build\Ramp! Rust.exe`. È un file solo: non si installa e si può copiare dove si vuole.
- **In due**: dal menu `John waits for Jack` su un PC e `Join a game with Jack` sull'altro, oppure si inquadra il
  codice QR con il telefono, collegato alla stessa rete Wi-Fi. La pagina per il telefono la consegna il gioco stesso.
  Mentre si gioca con John il codice resta sempre in basso a destra.
- **Jack** c'è solo quando qualcuno lo comanda: compare sfumando quando il giocatore si collega. Se muore, dopo qualche
  secondo svanisce e ricompare alla partenza; se il giocatore se ne va, svanisce e basta.
- La prima volta Windows chiede se il gioco può usare la rete: va permesso sulle reti private. Porte: TCP 21170
  (pagina e partita), UDP 21171 (ricerca delle partite).
- **Se il telefono non si collega**: usa la stessa rete Wi-Fi del PC (non i dati del cellulare né la rete ospiti). Il codice
  resta valido anche a partita cominciata. Quando il telefono apre la pagina il PC scrive `Phone found`; se poi il gioco
  non parte, il PC mostra il motivo. Se `Phone found` non compare, il telefono non raggiunge il PC.
- **Tasti**: frecce, Spazio salta, Invio usa l'arma, Tab cambia arma, F11 o Alt+Invio schermo intero.
- **A livello finito** compare il pulsante per ricominciare: `R`, un clic o un tocco, Start sul gamepad, OK sul televisore.
  In due può premerlo anche Jack: la partita riparte per tutti e due senza ricollegarsi.
- **Debug**: avviando `Build\Ramp! Rust debug.bat`, o l'exe con l'opzione `debug`, i tasti numerici servono a provare il
  livello. `0` mostra l'elenco dei tasti sullo schermo, e premuto di nuovo lo toglie. `1` porta al cubo, `2` alla piattaforma
  prima del maiale con le frecce, `3` a quella degli invasori spaziali, `4` accanto alla porta finale. `5` aggiunge una
  moneta, `6` un'astronave, `7` un sasso, `8` l'invulnerabilità, fino a 8 oggetti. Ombrello, botte e bomba non ci sono:
  in questo livello non fanno nulla.
- **Gamepad**: levetta o croce, A salta, X usa l'arma, Y cambia. **Joystick**: pulsanti 1, 2 e 3.
- **Fire TV** (`Build\Ramp-FireTV.apk`): controller Bluetooth come sopra. Telecomando: anello, OK o Play salta, Avanti
  veloce usa l'arma, Indietro veloce o Menu la cambia. OK premuto appena lasciato l'anello salta in quella direzione.
  Indietro due volte torna al menu; dal menu chiude il gioco.

## Diverso dalle versioni Unity

- I 9 cubi partono mischiati; si completano quando ogni riga è di un colore solo (anche in un altro ordine).
- Dietro il muro (dopo la birra) non si prendono i diamanti.
- Il robot beve la lattina più a lungo prima di esplodere.
- Le casse scendono in primo piano; a terra le margherite stanno loro davanti.

## Costruirlo

    rustup target add wasm32-unknown-unknown
    .\costruisci.ps1

APK per Fire TV, dopo il comando precedente (gli strumenti che servono sono elencati all'inizio dello script):

    rustup target add armv7-linux-androideabi aarch64-linux-android
    .\costruisci-apk.ps1

Comandi e menu del televisore si provano anche sul PC con `$env:RUSTFLAGS = '--cfg tv'; cargo run`.

Prove automatiche (regole, fisica e rete): `cargo test`

## Com'è fatto

| File | Cosa contiene |
|---|---|
| `world.rs`, `player.rs`, `physics.rs`, `gui.rs` | regole e fisica, con gli stessi tempi e le stesse misure di Unity |
| `data.rs`, `assets/` | livello e animazioni esportati da Unity, immagini, suoni |
| `meshkit.rs`, `props.rs`, `scenery.rs`, `body.rs`, `factory.rs`, `model.rs` | i modelli 3D, costruiti dal programma |
| `render.rs`, `hud.rs` | grafica (OpenGL / WebGL 2), ombre, scritte |
| `net.rs`, `session.rs`, `qr.rs` | collegamento WebSocket, server della pagina, ricerca, partita in due, codice QR |
| `menu.rs`, `controls.rs`, `audio.rs`, `app.rs` | menu, comandi, suoni, ciclo del gioco |
| `web/` | pagina e JavaScript per il browser |
| `android/` | attività Java, manifesto e immagini dell'APK |
| `musica/` | programma (Node) che compone la musica del cabinato, «La banda storta», e altri due brani originali |

La musica si rigenera con `node musica/componi.cjs 2 banda.wav`; con ffmpeg si convertono poi `assets/snd/sottofondo.ogg`
(`-af volume=-6.7dB -b:a 84k`) e `web/snd/sottofondo.mp3` (`-af volume=-6.1dB -ac 1 -b:a 128k`).

Librerie usate: miniquad (finestra e grafica), quad-snd (suoni PC e TV), gilrs (gamepad PC), fontdue (caratteri), png.
