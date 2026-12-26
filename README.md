# Ramp!

*Un platform 2D del 2014, bruttino ma sincero, tornato in vita tre volte.*

![Ramp! nella versione in Rust](docs/rust-birra.jpg)

**[⬇ Scarica Ramp! per Windows](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp!%20Rust.exe)** (9 MB, versione in Rust): è un file solo, non
si installa e contiene anche la versione per il browser del telefono.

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

| | Tastiera | Gamepad |
|---|---|---|
| Muoversi, salire e scendere | Frecce | Levetta o croce |
| Saltare | Spazio | A |
| Usare l'arma | Invio | X |
| Cambiare arma | Tab | Y |

Sul telefono compaiono i pulsanti sullo schermo.

### In due

- **Due PC** sulla stessa rete: uno sceglie *John waits for Jack*, l'altro *Join a game with Jack*.
- **PC e telefono**: si inquadra il codice QR del menu e Jack si gioca nel browser, senza installare nulla. La pagina la
  consegna il gioco stesso, quindi il telefono deve stare sulla **stessa Wi-Fi** del PC.

I due giocatori devono usare la stessa versione del gioco: le versioni Unity e quella in Rust non si parlano fra loro.
Al primo avvio Windows chiede il permesso di usare la rete.

## Le tre versioni

| Cartella | In breve | Tecnologia |
|---|---|---|
| [`Ramp_Unity6`](Ramp_Unity6) | L'originale convertito all'Unity di oggi | Unity 6.7 (`6000.7.1f1`), grafica 2D |
| [`Ramp_3D`](Ramp_3D) | Lo stesso progetto Unity, con la grafica in 3D | Unity 6.7 (`6000.7.1f1`), modelli 3D costruiti dal codice |
| [`Ramp_Rust`](Ramp_Rust) | Il gioco 3D riscritto, senza Unity | Rust, OpenGL, WebAssembly |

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
diventa WebAssembly per il browser del telefono.

È anche la più curata negli ultimi dettagli. Rispetto alle altre due:

- i cubi partono mischiati, e si completano quando ogni riga è di un colore solo;
- chi passa ubriaco dietro il muro non prende i diamanti;
- le bevute di John, Jack e Mr ROB si vedono molto meglio;
- le casse scendono sempre in primo piano;
- Jack può entrare dal telefono anche a partita cominciata.

![Il rompicapo dei cubi, con le istruzioni](docs/rust-cubi.jpg)

## Costruire e provare

Il repository contiene i sorgenti e tutto quello che serve per ricostruire gli eseguibili. Già pronto c'è solo quello
della versione in Rust: [`Ramp! Rust.exe`](Ramp_Rust/Build/Ramp!%20Rust.exe). Non è firmato, quindi al primo avvio Windows
può chiedere conferma. Le due versioni Unity vanno costruite.

### Rust

Servono Windows e [Rust](https://rustup.rs).

```powershell
cd Ramp_Rust
rustup target add wasm32-unknown-unknown
.\costruisci.ps1
```

Lo script costruisce prima la versione web e poi il programma che la contiene: `Build\Ramp! Rust.exe`, un file solo che
non va installato. Le prove automatiche di regole, fisica e rete si lanciano con `cargo test`. Altri dettagli, compreso
cosa fare se il telefono non si collega, sono in [`LEGGIMI.md`](Ramp_Rust/LEGGIMI.md).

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
