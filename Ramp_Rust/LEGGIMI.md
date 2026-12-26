# Ramp! in Rust

Lo stesso gioco della versione 3D (`Ramp_3D`), senza Unity: un solo programma in Rust, che diventa sia l'exe per
Windows sia il WebAssembly per il browser.

- **Giocare**: `Build\Ramp! Rust.exe`. È un file solo: non si installa e si può copiare dove si vuole.
- **In due**: dal menu `John waits for Jack` su un PC e `Join a game with Jack` sull'altro, oppure si inquadra il
  codice QR con il telefono, collegato alla stessa rete Wi-Fi. La pagina per il telefono la consegna il gioco stesso.
- La prima volta Windows chiede se il gioco può usare la rete: va permesso sulle reti private. Porte: TCP 21170
  (pagina e partita), UDP 21171 (ricerca delle partite).
- **Se il telefono non si collega**: usa la stessa rete Wi-Fi del PC (non i dati del cellulare né la rete ospiti). Il codice
  resta valido anche a partita cominciata. Quando il telefono apre la pagina il PC scrive `Phone found`; se poi il gioco
  non parte, il PC mostra il motivo. Se `Phone found` non compare, il telefono non raggiunge il PC.
- **Tasti**: frecce, Spazio salta, Invio usa l'arma, Tab cambia arma, F11 o Alt+Invio schermo intero.
- **Gamepad**: levetta o croce, A salta, X usa l'arma, Y cambia. **Joystick**: pulsanti 1, 2 e 3.

## Diverso dalle versioni Unity

- I 9 cubi partono mischiati; si completano quando ogni riga è di un colore solo (anche in un altro ordine).
- Dietro il muro (dopo la birra) non si prendono i diamanti.
- Il robot beve la lattina più a lungo prima di esplodere.
- Le casse scendono in primo piano; a terra le margherite stanno loro davanti.

## Costruirlo

    rustup target add wasm32-unknown-unknown
    .\costruisci.ps1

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

Librerie usate: miniquad (finestra e grafica), quad-snd (suoni PC), gilrs (gamepad PC), fontdue (caratteri), png.
