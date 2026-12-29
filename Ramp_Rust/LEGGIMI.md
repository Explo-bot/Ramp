# Ramp! in Rust

Lo stesso gioco della versione 3D (`Ramp_3D`), senza Unity: un solo programma in Rust, che diventa l'exe per
Windows, il WebAssembly per il browser, l'APK per Amazon Fire TV e il programma homebrew per Nintendo Switch.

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
- **Tasti**: frecce, Spazio salta, Invio usa l'arma, Tab cambia arma, M mostra tutto il quadro o torna al personaggio, F11 o
  Alt+Invio schermo intero.
- **Uscire**: Esc (Select sul gamepad, Indietro sul telecomando) apre il cartello «Wake up?»: si continua, si torna al menu o si
  chiude il gioco. Il gioco intanto si ferma, tranne quando Jack è nello stesso quadro. Dal menu, Esc chiude il gioco.
- **I quadri** sono undici: quello del 2014 e altri dieci ispirati ai libri. Passando la porta si perdono gli oggetti, ma non i
  punti, e non si torna indietro. In due, chi passa la porta porta con sé anche l'altro, se è nello stesso quadro.
- **Ogni quadro nuovo sale** da sinistra in basso alla porta in alto a destra. Gli oggetti indispensabili si trovano sui piedistalli
  lungo la strada o in una gabbia, che si apre vincendo il minigioco; le casse ACME portano solo cianfrusaglie e invulnerabilità.
- **Chi muore** sceglie: `R` riparte dal quadro in cui si trova, `N` dall'inizio. In due la scelta vale solo per chi è morto:
  se torna all'inizio, l'altro resta nel quadro in cui era arrivato e continua da lì. Si può quindi giocare in due quadri
  diversi; quando chi è rimasto indietro raggiunge l'altro, si ritrovano nella stessa partita.
- **A gioco finito** compare il pulsante per ricominciare: `R`, un clic o un tocco, Start sul gamepad, OK sul televisore.
  In due riparte solo chi lo preme, senza ricollegarsi.
- **Debug dappertutto**: tenendo premuto per 3 secondi il tasto che mostra tutto il quadro (M, Start, Menu sul telecomando, MAP sul telefono,
  + sulla Switch) si apre l'elenco qui sotto, da scorrere con su e giù e confermare con il tasto del salto, oppure da toccare. Dopo uno
  spostamento l'elenco si chiude, dopo un oggetto resta aperto. Nel menu iniziale lo stesso tasto accende e spegne la modalità.
- **Debug su PC**: avviando `Build\Ramp! Rust debug.bat`, o l'exe con l'opzione `debug`, i tasti numerici servono a provare il
  livello. `0` mostra l'elenco dei tasti sullo schermo, e premuto di nuovo lo toglie. `1` porta al cubo, `2` alla piattaforma
  prima del maiale con le frecce, `3` a quella degli invasori spaziali, `4` accanto alla porta finale. `5` aggiunge una
  moneta, `6` un'astronave, `7` un sasso, `8` l'invulnerabilità, fino a 8 oggetti. Ombrello, botte e bomba non ci sono:
  in questo livello non fanno nulla. Negli altri quadri l'elenco cambia: i posti, gli oggetti che servono lì e il passaggio al
  quadro seguente. Con `"Ramp! Rust.exe" debug 4` si parte dal quadro 4; 12 è il risveglio finale.
- **Gamepad**: levetta o croce, A salta, X usa l'arma, Y cambia, Start mostra tutto il quadro, Select per uscire. **Joystick**: pulsanti 1, 2 e 3.
- **Fire TV** (`Build\Ramp-FireTV.apk`): controller Bluetooth come sopra. Telecomando: anello, OK o Play salta, Avanti
  veloce usa l'arma, Indietro veloce la cambia, Menu mostra tutto il quadro. OK premuto appena lasciato l'anello salta in quella direzione.
  Indietro chiede se uscire; dal menu chiude il gioco, come il pulsante «Exit the game».
- **Nintendo Switch** (`Build\Ramp.nro`, solo per console che possono eseguire homebrew): si copia nella cartella `switch` della scheda SD e
  si apre dall'Homebrew Menu. Levetta sinistra o frecce, A o B salta, Y o ZR usa l'arma, X o ZL la cambia, + mostra tutto il quadro, - per
  uscire; nei menu A sceglie e B torna indietro. Gli errori finiscono in `switch/Ramp.log`. Non è ancora stato provato su una console vera.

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

`Ramp.nro` per la Switch, sempre dopo `costruisci.ps1` e con Docker acceso (il compilatore sta in un contenitore):

    .\costruisci-switch.ps1

Il gioco diventa WebAssembly, come per il browser; `wasm2c` lo traduce in C, e `switch/main.c` fa quello che nel browser fa il JavaScript. Lo
stesso codice si compila anche per Linux e si prova senza console: `switch/prova.sh`.

Comandi e menu del televisore si provano anche sul PC con `$env:RUSTFLAGS = '--cfg tv'; cargo run`.

Prove automatiche (regole, fisica e rete): `cargo test`

## Com'è fatto

| File | Cosa contiene |
|---|---|
| `world.rs`, `player.rs`, `physics.rs`, `gui.rs` | regole e fisica, con gli stessi tempi e le stesse misure di Unity |
| `data.rs`, `assets/` | livello e animazioni esportati da Unity, immagini, suoni |
| `meshkit.rs`, `props.rs`, `scenery.rs`, `body.rs`, `factory.rs`, `model.rs` | i modelli 3D, costruiti dal programma |
| `stage.rs`, `maps.rs` | i quadri dal secondo in poi: le regole e le mappe, scritte come testo (in `maps.rs` c'è la spiegazione dei comandi) |
| `toys.rs`, `cast.rs`, `sets.rs`, `detail.rs`, `dreams.rs` | i loro modelli: oggetti, personaggi, varchi e scene, particolari, sfondi |
| `gait.rs` | il passo di chi cammina: il piede a terra non scivola, ginocchia e caviglie lo seguono |
| `tests.rs`, `explorer.rs` | le prove; `explorer.rs` è un giocatore automatico che finisce ogni quadro con i comandi veri |
| `render.rs`, `hud.rs` | grafica (OpenGL / WebGL 2), ombre, scritte |
| `net.rs`, `session.rs`, `qr.rs` | collegamento WebSocket, server della pagina, ricerca, partita in due, codice QR |
| `menu.rs`, `controls.rs`, `audio.rs`, `app.rs` | menu, comandi, suoni, ciclo del gioco |
| `web/` | pagina e JavaScript per il browser |
| `net_switch.rs`, `switch/` | la rete senza thread, il programma C sotto al gioco e gli script per la Switch |
| `android/` | attività Java, manifesto e immagini dell'APK |
| `musica/` | programma (Node) che compone la musica del cabinato, «La banda storta», e altri due brani originali; `quadri.cjs` compone le musiche dei dieci quadri nuovi |

La musica si rigenera con `node musica/componi.cjs 2 banda.wav`; con ffmpeg si convertono poi `assets/snd/sottofondo.ogg`
(`-af volume=-6.7dB -b:a 84k`) e `web/snd/sottofondo.mp3` (`-af volume=-6.1dB -ac 1 -b:a 128k`). Quelle dei quadri con
`node musica/quadri.cjs 1 quadro1.wav` (da 1 a 10), portate con ffmpeg a -19,5 LUFS in `assets/snd/quadro1.ogg` (`-q:a 3.5`) e
`web/snd/quadro1.mp3` (`-b:a 112k`). Il gioco le carica solo quando si entra nel loro quadro.

Librerie usate: miniquad (finestra e grafica), quad-snd (suoni PC e TV), gilrs (gamepad PC), fontdue (caratteri), png.
