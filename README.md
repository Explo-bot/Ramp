# Ramp!

*Un platform 2D del 2014, bruttino ma sincero, tornato in vita tre volte.*

![Ramp! nella versione in Rust](docs/rust-birra.jpg)

**[⬇ Scarica Ramp! per Windows](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp!%20Rust.exe)** (9 MB): è un file solo e non si installa.<br>
**[⬇ Scarica Ramp! per Amazon Fire TV](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk)** (APK, 15 MB): [come si installa](#installare-lapk-su-fire-tv).

Sono entrambi la versione in Rust, e contengono anche quella per il browser del telefono.

## La storia

Nel 2014, preso da un colpo di testa, ho deciso di frequentare il corso di **Online Game Design** in Unimi. Il corso mi
ha portato alla realizzazione di un semplice platform 2D (visto a distanza di anni posso dire anche piuttosto bruttino),
fatto con Unity, allora alla versione 4.x. Lo studio di produzione si chiamava *One-Man Games*, e il nome dice già tutto
sull'organico.

Finito il corso, il gioco è rimasto dimenticato sul mio hard disk per una dozzina d'anni. Poi l'ho ritrovato e mi sono
chiesto se si potesse ancora far partire. La risposta è in questo repository, che contiene **lo stesso gioco in tre
versioni**: prima portato all'Unity di oggi, poi ridisegnato in 3D, infine riscritto da capo in Rust, senza Unity.
Il lavoro di recupero è stato fatto con l'aiuto di Claude Code.

| 2014, Unity 4 | Unity 6, 2D |
|:---:|:---:|
| ![La versione originale](docs/originale-2014.jpg) | ![La versione migrata](docs/unity6-2d.jpg) |
| **Unity 6, grafica 3D** | **Rust, senza Unity** |
| ![La versione con grafica 3D](docs/unity6-3d.jpg) | ![La versione in Rust](docs/rust-robot.jpg) |

## Il gioco

John, da solo o con Jack, deve attraversare uno strano sogno e raggiungere il portone **OMG** in cima al livello.
Lungo la strada si raccolgono diamanti e casse ACME piovute dal cielo col paracadute, e si incontrano:

- **Mr ROB**, un robot da evitare, con una debolezza per le lattine di Grog;
- **un maiale** che tira frecce appeso a una corda;
- **un cabinato**, un telecomando e un'astronave con cui affrontare una vecchia conoscenza dei videogiochi;
- **i cubi colorati**, un piccolo rompicapo da risolvere spingendo righe e colonne;
- **un boccale di birra** con la scritta *Drink me*, che costa punti e ha le sue conseguenze.

Il livello è pieno di omaggi ai classici da sala giochi. Alcune armi, invece, rispondono ancora *N Y I*
(*not yet implemented*): nel 2014 il tempo era finito, e mi è sembrato giusto lasciarle così.

### Comandi

| | Tastiera | Gamepad | Telecomando Fire TV |
|---|---|---|---|
| Muoversi, salire e scendere | Frecce | Levetta o croce | Anello |
| Saltare | Spazio | A | OK o Play/Pausa |
| Usare l'arma | Invio | X o grilletto destro | Avanti veloce |
| Cambiare arma | Tab | Y o grilletto sinistro | Indietro veloce o Menu |
| Ricominciare, a livello finito | R o clic | Start (A sul Fire TV) | OK |
| Tornare al menu (solo Fire TV) | | Indietro, due volte | Indietro, due volte |

Sul telefono compaiono i pulsanti sullo schermo. Sul Fire TV il controller Bluetooth si abbina dalle impostazioni del
televisore: non serve configurare nulla nel gioco.

Per provare il livello su PC c'è l'opzione `debug` (la usa [`Ramp! Rust debug.bat`](Ramp_Rust/Build/Ramp!%20Rust%20debug.bat), da tenere accanto all'exe): il tasto `0` mostra e
toglie l'elenco dei tasti; da `1` a `4` si va al cubo, alla piattaforma prima del maiale, a quella degli invasori spaziali
e alla porta finale; da `5` a `8` si aggiungono una moneta, un'astronave, un sasso e l'invulnerabilità.

### In due

- **Due PC** sulla stessa rete: uno sceglie *John waits for Jack*, l'altro *Join a game with Jack*.
- **PC o Fire TV e telefono**: si inquadra il codice QR del menu e Jack si gioca nel browser, senza installare nulla. La pagina la
  consegna il gioco stesso, quindi il telefono deve stare sulla **stessa Wi-Fi**.
- **PC e Fire TV**, con la versione in Rust, si trovano fra loro come due PC.

I due giocatori devono usare la stessa versione del gioco: le versioni Unity e quella in Rust non si parlano fra loro.
Al primo avvio Windows chiede il permesso di usare la rete.

## Le tre versioni

| Cartella | In breve | Tecnologia |
|---|---|---|
| [`Ramp_Unity6`](Ramp_Unity6) | L'originale convertito all'Unity di oggi | Unity 6.7 (`6000.7.1f1`), grafica 2D |
| [`Ramp_3D`](Ramp_3D) | Lo stesso progetto Unity, con la grafica in 3D | Unity 6.7 (`6000.7.1f1`), modelli 3D costruiti dal codice |
| [`Ramp_Rust`](Ramp_Rust) | Il gioco 3D riscritto, senza Unity | Rust, OpenGL, WebAssembly; Windows e Fire TV |

### 1. Ramp_Unity6: la conversione dell'originale

È il gioco del 2014, scritto per Unity 4.x, portato all'Unity attuale. Disegni, suoni, livello e regole sono quelli di
allora. È cambiato quello che nel frattempo era sparito da Unity:

- la vecchia rete integrata è stata riscritta su Unity Transport, con la ricerca automatica delle partite;
- i comandi usano l'Input System, quindi funzionano anche gamepad e joystick;
- menu e punteggi sono stati rifatti con l'interfaccia attuale, e la grafica passa per URP 2D;
- in più c'è la versione web, per giocare con Jack dal telefono.

### 2. Ramp_3D: lo stesso gioco con la grafica 3D

Parte dal progetto precedente e ne cambia solo l'aspetto. Resta un platform 2D, con le stesse regole, la stessa fisica e
la stessa rete, ma personaggi, oggetti e fondali sono modelli 3D con luci e ombre. I modelli non sono file importati: li
costruisce il codice, in `Assets/Scripts/View3D`. Sotto il cofano gli sprite del 2014 ci sono ancora, invisibili, e
decidono posizioni e animazioni.

### 3. Ramp_Rust: senza Unity

È la versione 3D riscritta da capo in Rust, **senza Unity e senza le sue librerie**: fisica, animazioni, grafica, rete e
menu sono nel repository, e si appoggiano solo a poche piccole librerie aperte per finestra, suoni, gamepad, caratteri e
immagini. Livello e animazioni sono stati esportati dal progetto Unity, e i movimenti sono confrontati con quelli
misurati lì. Il risultato è un solo eseguibile di circa 9 MB, contro gli oltre 130 MB di una build Unity. Lo stesso codice
diventa WebAssembly per il browser del telefono e un APK per Amazon Fire TV.

È anche la più curata negli ultimi dettagli. Rispetto alle altre due:

- i cubi partono mischiati, e si completano quando ogni riga è di un colore solo;
- chi passa ubriaco dietro il muro non prende i diamanti;
- le bevute di John, Jack e Mr ROB si vedono molto meglio;
- le casse scendono sempre in primo piano;
- il paracadute delle casse si affloscia e si ripiega con un movimento continuo;
- Jack può entrare dal telefono anche a partita cominciata: il codice QR resta sempre in basso a destra;
- Jack c'è solo quando qualcuno lo comanda: compare sfumando e, se muore, svanisce e ricompare alla partenza;
- il cabinato suona una musica nuova, «La banda storta», composta apposta per il gioco.

![Il rompicapo dei cubi, con le istruzioni](docs/rust-cubi.jpg)

## Costruire e provare

Il repository contiene i sorgenti e tutto quello che serve per ricostruire gli eseguibili. Già pronti ci sono solo quelli
della versione in Rust; le due versioni Unity vanno costruite.

- Windows: [`Ramp! Rust.exe`](Ramp_Rust/Build/Ramp!%20Rust.exe). Non è firmato, quindi al primo avvio Windows può chiedere
  conferma.
- Fire TV: [`Ramp-FireTV.apk`](Ramp_Rust/Build/Ramp-FireTV.apk).

### Installare l'APK su Fire TV

Serve un Fire TV con **Fire OS** e OpenGL ES 3. I modelli con Vega OS non accettano APK, e i più vecchi, come il Fire TV
Stick di seconda generazione, si fermano a OpenGL ES 2.

> L'APK è una prima versione: è stato costruito e controllato sul PC, ma non ancora provato su un Fire TV.

1. Sul Fire TV si apre *Impostazioni > La mia Fire TV > Opzioni sviluppatore*. Se la voce manca, compare premendo sette
   volte OK sul nome del dispositivo in *Informazioni*.
2. Si installa dallo store Amazon l'app **Downloader** e, nelle opzioni sviluppatore, le si permette di installare app
   sconosciute.
3. In Downloader si scrive l'indirizzo
   `https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk` e si conferma l'installazione.

In alternativa, da un PC con `adb` e il *Debug ADB* attivo sul televisore: `adb connect <indirizzo del Fire TV>` e poi
`adb install -r Ramp-FireTV.apk`.

### Rust

Servono Windows e [Rust](https://rustup.rs).

```powershell
cd Ramp_Rust
rustup target add wasm32-unknown-unknown
.\costruisci.ps1
```

`costruisci.ps1` costruisce prima la versione web e poi il programma che la contiene: `Build\Ramp! Rust.exe`, un file solo che
non va installato. Le prove automatiche di regole, fisica e rete si lanciano con `cargo test`. Altri dettagli, compreso
cosa fare se il telefono non si collega, sono in [`LEGGIMI.md`](Ramp_Rust/LEGGIMI.md).

Per l'APK, dopo `costruisci.ps1`, si lancia `costruisci-apk.ps1`: gli strumenti Android che servono sono elencati all'inizio
dello script. Non servono né Android Studio né Gradle.

### Unity

Serve Unity `6000.7.1f1` con il modulo *Web Build Support*.

1. Si apre `Ramp_Unity6` oppure `Ramp_3D` da Unity Hub. La scena è `Assets/Scenes/Demo.unity`.
2. Dal menu **Ramp!** si sceglie *Crea versione web*: è quella che il gioco consegna ai telefoni.
3. Sempre dal menu **Ramp!** si sceglie *Crea build Windows*, che incorpora la versione web appena creata.

L'ordine conta: le due versioni devono essere allineate. Le prove automatiche sono in `Assets/Tests`.

## Note

- È un progetto didattico, senza scopo di lucro, pubblicato per nostalgia e per divertimento.
- Font, effetti sonori, musiche e alcune immagini risalgono al 2014 e possono appartenere ai rispettivi autori; nomi e
  personaggi citati appartengono ai legittimi proprietari. Chi riconosce qualcosa di suo può aprire una *issue*.
