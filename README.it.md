# Ramp!

[English](README.md) | **Italiano**

*Un platform 2D del 2014, bruttino ma sincero, tornato in vita tre volte.*

![Ramp! nella versione in Rust](docs/rust-birra.jpg)

**[⬇ Scarica Ramp! per Windows](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp!%20Rust.exe)** (21 MB): è un file solo e non si installa.<br>
**[⬇ Scarica Ramp! per Amazon Fire TV](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk)** (APK, 37 MB): [come si installa](#installare-lapk-su-fire-tv).<br>
**[⬇ Scarica Ramp! per Nintendo Switch](https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp.nro)** (homebrew, 27 MB), per le console che possono eseguire homebrew: [come si installa](#homebrew-per-nintendo-switch).

Sono tutti la versione in Rust, e contengono anche quella per il browser del telefono.

## La storia

Nel 2014, preso da un colpo di testa, ho deciso di frequentare il corso di **[Online Game Design](https://www.unimi.it/it/corsi/insegnamenti-dei-corsi-di-laurea/2026/online-game-design-0)** in Unimi. Il corso mi ha portato alla realizzazione di un semplice platform 2D (visto a distanza di anni posso dire anche piuttosto bruttino),
fatto con Unity, allora alla versione 4.x. Lo studio di produzione si chiamava *One-Man Games*, e il nome dice già tutto sull'organico.

Finito il corso, il gioco è rimasto dimenticato sul mio hard disk per una dozzina d'anni, con molte idee ancora non implementate e un solo livello. Poi l'ho ritrovato e mi sono chiesto se si potesse ancora far partire. La risposta è in questo repository, che contiene **lo stesso gioco in tre versioni**: prima portato all'Unity di oggi, aggiunta la possibilità di giocare con lo smartphone tramite il QR-Code, poi ridisegnato in 3D, infine riscritto da capo in Rust, senza Unity.
Il lavoro di recupero è stato realizzato con il **fondamentale supporto di Claude Code**, che ha gestito integralmente gli aspetti tecnici legati alle conversioni e alle successive evolutive.

Com'è andata, richiesta per richiesta, è raccontato in **[i prompt e il diario delle decisioni](docs/diary.it.md)**: che cosa è stato chiesto, che cosa è stato scelto e perché, che cosa è andato storto.

| 2014, Unity 4 | Unity 6, 2D |
|:---:|:---:|
| ![La versione originale](docs/originale-2014.jpg) | ![La versione migrata](docs/unity6-2d.jpg) |
| **Unity 6, grafica 3D** | **Rust, senza Unity** |
| ![La versione con grafica 3D](docs/unity6-3d.jpg) | ![La versione in Rust](docs/rust-robot.jpg) |

## Il gioco

John, da solo o con Jack, deve attraversare uno strano sogno e raggiungere il portone **OMG** in cima al livello.
Nella versione in Rust il portone non è più la fine: dietro ci sono [altri dieci quadri](#i-quadri).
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
| Cambiare arma | Tab | Y o grilletto sinistro | Indietro veloce |
| Vedere tutto il quadro, e tornare al personaggio | M | Start | Menu |
| Ripartire dal quadro, dopo essere morti | R o clic | A | OK |
| Ripartire dall'inizio, dopo essere morti | N o clic | A, dopo averlo scelto | OK, dopo averlo scelto |
| Ricominciare, a gioco finito | R o clic | Start (A sul Fire TV) | OK |
| Uscire | Esc | Select (Indietro) | Indietro |

Sulla Nintendo Switch: levetta sinistra o frecce, **A** o **B** per saltare, **Y** o **ZR** per l'arma, **X** o **ZL** per cambiarla, **+** per
vedere tutto il quadro, **-** per uscire. Lo schermo a tocco funziona come sul telefono.

Sul telefono compaiono i pulsanti sullo schermo. Sul Fire TV il controller Bluetooth si abbina dalle impostazioni del
televisore: non serve configurare nulla nel gioco.

In partita **Esc** apre il cartello *Wake up?*, «Ti svegli?», e intanto il sogno si ferma: si può continuare a sognare, tornare al
menu o chiudere il gioco. Premuto di nuovo, riprende da dov'era. Nel menu iniziale chiude il gioco. Sul Fire TV si fa lo stesso con
il tasto Indietro del telecomando, e il menu ha anche il pulsante *Exit the game*. Con Jack nello stesso quadro il gioco non si
ferma mentre si decide, e se a uscire è John finisce anche la partita di Jack.

Il tasto M, l'uscita con Esc, la scelta dopo la morte e i quadri dal secondo in poi ci sono solo nella versione in Rust.

Per provare i quadri c'è la modalità debug. In tutte le versioni in Rust si tiene **premuto per tre secondi** il tasto che mostra tutto il quadro
(M, Start, Menu sul telecomando, MAP sul telefono, + sulla Switch): si apre un elenco, da scorrere con su e giù e confermare con il tasto del
salto, oppure da toccare. Dalla tastiera valgono anche i numeri. Nel menu iniziale lo stesso tasto accende e spegne la modalità.

Su PC c'è anche l'opzione `debug` (la usa [`Ramp! Rust debug.bat`](Ramp_Rust/Build/Ramp!%20Rust%20debug.bat), da tenere accanto all'exe): il tasto `0` mostra e
toglie l'elenco dei tasti; da `1` a `4` si va al cubo, alla piattaforma prima del maiale, a quella degli invasori spaziali
e alla porta finale; da `5` a `8` si aggiungono una moneta, un'astronave, un sasso e l'invulnerabilità. Negli altri quadri
l'elenco cambia, e un numero dopo `debug` fa partire direttamente da lì: `"Ramp! Rust.exe" debug 4` apre il quadro 4, quello di Oz.

### In due

- **Due PC** sulla stessa rete: uno sceglie *John waits for Jack*, l'altro *Join a game with Jack*. Vale anche se John sta già giocando.
- **PC, Fire TV o Switch e telefono**: si inquadra il codice QR del menu e Jack si gioca nel browser, senza installare nulla. La pagina la
  consegna il gioco stesso, quindi il telefono deve stare sulla **stessa Wi-Fi**.
- **PC, Fire TV e Switch**, con la versione in Rust, si trovano fra loro come due PC.

Nella versione in Rust Jack entra nel quadro in cui si trova John, ma poi ognuno va per la sua strada: chi muore e riparte
dall'inizio non trascina con sé l'altro, che continua dal quadro in cui era arrivato. Chi resta indietro può raggiungerlo.

I due giocatori devono usare la stessa versione del gioco: le versioni Unity e quella in Rust non si parlano fra loro.
Al primo avvio Windows chiede il permesso di usare la rete.

## I quadri

I quadri sono undici: il primo è quello del 2014, gli altri dieci sono nuovi, ci sono solo nella versione in Rust e si ispirano a classici della letteratura per ragazzi e del fumetto.

- Il gioco si chiama Ramp!, e quindi **si sale**: si parte in basso a sinistra e la porta d'uscita è in alto a destra. In mezzo ci
  sono rampe, scale, molle, venti, ascensori e piattaforme.
- Per passare servono degli **oggetti**. Uno o due si trovano lungo la strada, su un piedistallo; quello decisivo è **chiuso in una
  gabbia, che si apre vincendo il minigioco** del quadro. Le luci sopra la gabbia dicono a che punto si è.
- Le casse ACME non portano nulla di indispensabile: cianfrusaglie e, ogni tanto, l'invulnerabilità.
- In due il minigioco si gioca insieme, e quando la gabbia si apre c'è un oggetto per ciascuno.
- Si passa al quadro seguente da una porta a tema, e **si perdono tutti gli oggetti**. La porta da cui si è entrati è sbarrata:
  indietro non si torna.
- Chi muore sceglie se ripartire **da quel quadro** o **dall'inizio**.
- Il tasto **M** mostra tutto il quadro, come nelle immagini qui sotto; premuto di nuovo, torna al personaggio.
- Ogni quadro ha la sua musica, scritta apposta.

### 1. Insert Coin: una notte in sala giochi, 1984

![Il quadro 1 per intero](docs/quadro-1.jpg)

Il quadro del 2014, omaggio alle sale giochi degli anni '80. Tra diamanti, casse ACME e margherite ci sono un robot che beve Grog, un maiale che tira frecce, un cabinato acceso e una vecchia conoscenza che scende dal cielo in formazione. Si arriva in cima e si esce dal portone **OMG**.

- **Minigioco**: i cubi colorati e gli invasori spaziali.
- **Oggetti che servono**: nessuno è obbligatorio, ma un'astronave aiuta.
- **Musica**: «La banda storta», dal cabinato.

### 2. Alice nel Paese delle Meraviglie

![Il quadro 2 per intero](docs/quadro-2.jpg)

*da Lewis Carroll.* Dai prati si sale di libro in libro, tra funghi, carte da gioco di guardia e teiere volanti, con lo Stregatto a fare da guida. La chiave è in alto, la porticina è più in là, e in cima alle rampe aspetta la Regina di Cuori.

- **Minigioco**: dipingere di rosso tutte le rose: ognuna cambia anche le vicine. Si vince la mazza da croquet.
- **Oggetti che servono**: chiave d'oro, mazza da croquet a forma di fenicottero.
- **Musica**: un valzer un po' storto, da carillon.

### 3. Peter Pan e Wendy

![Il quadro 3 per intero](docs/quadro-3.jpg)

*da J. M. Barrie.* Dalla spiaggia si vola fin sulla scogliera dell'Isola che non c'è, sopra la sirena, i gabbiani e le palle di cannone, e da lì si sale fino a Capitan Uncino. Con la polvere di fata si vola, ma solo per dodici secondi.

- **Minigioco**: acchiappare tre volte Trilli, che si posa su una campanula e scappa verso un'altra. Si vince la polvere di fata.
- **Oggetti che servono**: polvere di fata, sveglia (Capitan Uncino non la sopporta).
- **Musica**: una giga da pirati.

### 4. Il meraviglioso mago di Oz

![Il quadro 4 per intero](docs/quadro-4.jpg)

*da L. Frank Baum.* La strada di mattoni gialli sale tra papaveri, mele lanciate dagli alberi e scimmie volanti. Passato il Boscaiolo di Latta, il ciclone solleva chi ci entra fino al prato dello Spaventapasseri; la Strega è ancora più su.

- **Minigioco**: le due brocche: con una da 5 galloni e una da 3 bisogna misurarne esattamente 4. Si vince il secchio d'acqua.
- **Oggetti che servono**: oliatore per il Boscaiolo di Latta, secchio d'acqua per la Strega.
- **Musica**: una passeggiata fischiettata.

### 5. Le avventure di Pinocchio

![Il quadro 5 per intero](docs/quadro-5.jpg)

*da Carlo Collodi.* Una scala porta alla passerella di cubi colorati, sospesa sull'acqua, dove il Gatto e la Volpe tengono banco. Poi il teatro di Mangiafuoco, i burattini appesi ai fili e, in cima, il Pescecane, qui in versione balena.

- **Minigioco**: il gioco dei bicchieri del Gatto e la Volpe. Si vince la moneta d'oro.
- **Oggetti che servono**: moneta d'oro per Mangiafuoco, pepe per far starnutire la balena.
- **Musica**: una tarantella col mandolino.

### 6. Il libro della giungla

![Il quadro 6 per intero](docs/quadro-6.jpg)

*da Rudyard Kipling.* Si sale tra gli alberi in cerca di banane, poi al vecchio tempio, e da lì un tronco fa da ascensore verso le piattaforme più alte, tra serpenti, pipistrelli e noci di cocco. Baloo dà i consigli, Shere Khan chiude la strada.

- **Minigioco**: ripetere senza errori il ritmo dei tamburi. Si vince la torcia.
- **Oggetti che servono**: banane per il Popolo delle Scimmie, torcia.
- **Musica**: marimba e tamburi, a passo dondolante.

### 7. Il vento tra i salici

![Il quadro 7 per intero](docs/quadro-7.jpg)

*da Kenneth Grahame.* Prima la prigione, da cui si esce travestiti; poi l'automobile rossa di Rospo, lanciata su per una lunga rampa sopra il fiume; infine Villa Rospo, in alto, dove si sono installate le donnole.

- **Minigioco**: la corsa in automobile in salita, saltando carretti di foglie e pecore. Si vince il randello.
- **Oggetti che servono**: cuffia da lavandaia, randello.
- **Musica**: un ragtime con la trombetta.

### 8. La storia di Peter Coniglio

![Il quadro 8 per intero](docs/quadro-8.jpg)

*da Beatrix Potter.* Un orto a terrazze, pieno di carote, cavoli e vasi che cadono. Il gatto bianco fa la guardia al cancello e, in cima, lo spaventapasseri aspetta la giacchetta di Peter.

- **Minigioco**: un, due, tre, stella con il signor McGregor: cogliere quattro carote, fermi quando si volta. Si vince la giacchetta.
- **Oggetti che servono**: pesce rosso, giacchetta blu.
- **Musica**: una melodia pizzicata, in punta di piedi.

### 9. Jules Verne Adventures

![Il quadro 9 per intero](docs/quadro-9.jpg)

*da «Ventimila leghe sotto i mari» e «Dalla Terra alla Luna» di Jules Verne.* Due romanzi in un quadro solo, uno sopra l'altro. Si parte dal fondo del mare, tra scogli, alghe e banchi di pesci, con il Nautilus e un calamaro gigante; si risale in superficie, dove una barca porta all'isola del grande cannone; e si arriva sulla Luna, dove si salta molto più in alto e cadono le meteore.

- **Minigioco**: prendere la mira con il cannone e colpire la Luna. Si vince la pietra di luna.
- **Oggetti che servono**: arpione, polvere da sparo, pietra di luna per i Seleniti.
- **Musica**: organo e bolle, una marcetta, poi lo spazio.

### 10. Il viaggio meraviglioso di Nils Holgersson

![Il quadro 10 per intero](docs/quadro-10.jpg)

*da Selma Lagerlöf.* La Svezia sotto la neve, tra volpi, cornacchie e ghiaccioli. L'oca bianca porta in volo sopra il lago, sempre più su, fino alla Lapponia; e in cima, vicino al castello di Glimminge, ci sono i ratti neri da portare via.

- **Minigioco**: il volo in groppa all'oca, tra campanili, aquile e temporali. Si vince il flauto magico.
- **Oggetti che servono**: granturco per l'oca, flauto magico.
- **Musica**: una polska svedese col violino.

### 11. Little Nemo nel Paese dei Sogni

![Il quadro 11 per intero](docs/quadro-11.jpg)

*da Winsor McCay.* L'ultimo quadro: funghi a molla, lamponi giganti e stelle marine volanti. Con l'ombrello aperto ci si fa portare dal vento su per l'abisso di nuvole, fino al palazzo di Re Morfeo. Superata la porta, Nemo precipita, piomba nel suo letto e si sveglia, come nell'ultima vignetta di ogni tavola.

- **Minigioco**: acchiappare sei stelle cadenti. Si vince lo scettro di stelle.
- **Oggetti che servono**: ombrello, scettro di stelle per il drago.
- **Musica**: una ninna nanna che diventa parata.

## Le tre versioni

| Cartella | In breve | Tecnologia |
|---|---|---|
| [`Ramp_Unity6`](Ramp_Unity6) | L'originale convertito all'Unity di oggi | Unity 6.7 (`6000.7.1f1`), grafica 2D |
| [`Ramp_3D`](Ramp_3D) | Lo stesso progetto Unity, con la grafica in 3D | Unity 6.7 (`6000.7.1f1`), modelli 3D costruiti dal codice |
| [`Ramp_Rust`](Ramp_Rust) | Il gioco 3D riscritto, senza Unity | Rust, OpenGL, WebAssembly; Windows, Fire TV e Switch |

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
misurati lì. Il risultato è un solo eseguibile di circa 21 MB, musiche comprese, contro gli oltre 130 MB di una build Unity.
Lo stesso codice diventa WebAssembly per il browser del telefono, un APK per Amazon Fire TV e un programma homebrew per Nintendo Switch.

È anche la più curata negli ultimi dettagli. Rispetto alle altre due:

- i cubi partono mischiati, e si completano quando ogni riga è di un colore solo;
- chi passa ubriaco dietro il muro non prende i diamanti;
- le bevute di John, Jack e Mr ROB si vedono molto meglio;
- le casse scendono sempre in primo piano;
- il paracadute delle casse si affloscia e si ripiega con un movimento continuo;
- Jack può entrare dal telefono anche a partita cominciata: il codice QR resta sempre in basso a destra;
- Jack c'è solo quando qualcuno lo comanda: compare sfumando e, se muore, svanisce e ricompare alla partenza;
- personaggi e oggetti hanno molti più particolari, muovono ginocchia, caviglie, ali e palpebre, e camminano senza scivolare;
- chi incrocia John o Jack gli passa dietro, senza compenetrarlo;
- il cabinato suona una musica nuova, «La banda storta», composta apposta per il gioco;
- dopo il quadro del 2014 ce ne sono altri dieci, tutti in salita, con personaggi, minigiochi e musiche diversi;
- John e Jack leggono le istruzioni dei cubi tenendo il foglio per i bordi, come si deve;
- Mr ROB, arrivato in fondo alla sua piattaforma, torna sempre indietro.

![Il rompicapo dei cubi, con le istruzioni](docs/rust-cubi.jpg)

## Costruire e provare

Il repository contiene i sorgenti e tutto quello che serve per ricostruire gli eseguibili. Già pronti ci sono solo quelli
della versione in Rust; le due versioni Unity vanno costruite.

- Windows: [`Ramp! Rust.exe`](Ramp_Rust/Build/Ramp!%20Rust.exe). Non è firmato, quindi al primo avvio Windows può chiedere
  conferma.
- Fire TV: [`Ramp-FireTV.apk`](Ramp_Rust/Build/Ramp-FireTV.apk).
- Nintendo Switch: [`Ramp.nro`](Ramp_Rust/Build/Ramp.nro).

### Installare l'APK su Fire TV

Serve un Fire TV con **Fire OS** e OpenGL ES 3. I modelli con Vega OS non accettano APK, e i più vecchi, come il Fire TV
Stick di seconda generazione, si fermano a OpenGL ES 2.

> Provato su un Fire TV Stick 4K Max con Fire OS 7: circa 45 fotogrammi al secondo in partita. Sul televisore non è ancora stato provato il controller Bluetooth.

1. Sul Fire TV si apre *Impostazioni > La mia Fire TV > Opzioni sviluppatore*. Se la voce manca, compare premendo sette
   volte OK sul nome del dispositivo in *Informazioni*.
2. Si installa dallo store Amazon l'app **Downloader** e, nelle opzioni sviluppatore, le si permette di installare app
   sconosciute.
3. In Downloader si scrive l'indirizzo
   `https://github.com/Explo-bot/Ramp/raw/main/Ramp_Rust/Build/Ramp-FireTV.apk` e si conferma l'installazione.

In alternativa, da un PC con `adb` e il *Debug ADB* attivo sul televisore: `adb connect <indirizzo del Fire TV>` e poi
`adb install -r Ramp-FireTV.apk`.

### Homebrew per Nintendo Switch

Serve una console che possa già eseguire homebrew. Si copia `Ramp.nro` nella cartella `switch` della scheda SD e si apre dall'Homebrew
Menu. Se qualcosa va storto, il motivo è scritto in `switch/Ramp.log`.

> Non ancora provato su una console vera: lo stesso programma è stato provato solo su PC, compilato per Linux, con gioco, suoni, rete e pagina per il telefono.

Si costruisce con `costruisci-switch.ps1`, dopo `costruisci.ps1`. Serve Docker: il gioco diventa WebAssembly, `wasm2c` lo traduce in C, e gli
strumenti liberi di [devkitPro](https://devkitpro.org) ne fanno il `.nro`.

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
  personaggi citati appartengono ai legittimi proprietari. I modelli e le musiche dei quadri dal secondo in poi sono originali. Chi riconosce qualcosa di suo può aprire una *issue*.
