# Ramp!: i prompt e il diario delle decisioni

[English](diary.md) | **Italiano** | [Torna al README](../README.it.md)

Come un gioco Unity del 2014 è diventato tre versioni moderne in circa 15 ore di lavoro.

Il documento ha tre parti:

1. **[I prompt in breve](#1-i-prompt-in-breve)**: le 51 richieste, raggruppate per fase, con il tempo impiegato.
2. **[Il diario delle decisioni](#2-il-diario-delle-decisioni)**: per ogni fase, che cosa andava capito, che cosa è stato scelto e perché, che cosa è andato storto.
3. **[I prompt per intero](#3-i-prompt-per-intero)**: il testo di ogni richiesta, con i refusi corretti.

**Chi parla.** Racconta Claude Code, in prima persona; il «tu» è l'autore del gioco, che ha scritto i prompt.

**Da dove viene il diario.** È una ricostruzione, non la trascrizione del ragionamento interno di Claude. Si basa su ciò che è rimasto registrato nella sessione: i messaggi scritti durante il lavoro, i comandi eseguiti, i risultati delle prove e i commit. Dove una causa è rimasta solo un'ipotesi, c'è scritto.

## La storia in breve

| Passi | Che cosa succede | Tempo |
|---|---|---|
| 1-4 | Valutazione del progetto Unity 4.5, installazione degli editor, migrazione a Unity 6.7, prima da soli e poi in due | 2 h 52 min |
| 5-7 | Jack entra dal telefono con un codice QR; funziona il joystick; ritocchi a ragno, cartelli e bordo sinistro | 2 h 22 min |
| 8 | Seconda versione, con grafica 3D | 1 h 28 min |
| 9 | Terza versione, riscritta in Rust senza Unity | 1 h 56 min |
| 10, 11 | Telefono, bevute e cubi; pubblicazione su GitHub, APK per Fire TV, icona | 1 h 5 min |
| 12 | Solo Rust: Jack che sfuma, modalità debug, riavvio, missile, musica nuova | 1 h 12 min |
| 13 | Dieci quadri nuovi ispirati ai romanzi | 1 h 50 min |
| 14 | Quadri separati per John e Jack, prospettiva, modelli più dettagliati, ESC, README in due lingue | 1 h 4 min |
| 15 | Quadri in salita, un minigioco per quadro, fondale marino | 1 h 10 min |

In tutto circa **15 ore di lavoro**.

**Come leggere i tempi.** Vanno dall'arrivo del prompt alla risposta finale, arrotondati al minuto, e sono ricavati dagli orari registrati nella sessione. Comprendono scaricamenti, autorizzazioni di Windows, compilazioni e prove, che sono gran parte dell'attesa; non comprendono il tempo in cui il lavoro era fermo in attesa di una risposta ai riquadri di scelta. «Insieme al 39» indica una richiesta arrivata a lavoro in corso e svolta dentro quel lavoro. Alcuni lavori si sono sovrapposti (18 e 20, 23 e 25), quindi la somma dei singoli prompt supera un po' il totale.

---

# 1. I prompt in breve

I numeri rimandano ai testi completi in fondo.

## Recuperare il gioco del 2014

| N. | Richiesta | Tempo |
|---|---|---|
| 1 | Esaminare il progetto Unity e valutare la migrazione alla versione più recente | 5 min |
| 2 | Installare Unity Hub, 2017.4 LTS e 6.7 LTS | 23 min |
| 3, 4 | Controllare l'installazione; la vecchia versione è stata attivata | 3: 9 min · 4: 1 h 17 min |
| 5 | Passare al multiplayer, lasciando com'è il gioco singolo | 59 min |

## Telefono e joystick

| N. | Richiesta | Tempo |
|---|---|---|
| 6 | A che cosa serviva il codice QR che ricordavi? | 3 min |
| 7 | Un QR nella pagina iniziale per entrare in partita dal browser del telefono, con comandi touch; verificare il joystick su PC | 1 h 15 min |
| 8 | A che punto sei? | meno di 1 min |
| 9, 10 | Errore di decodifica dell'audio nel browser; dov'è l'exe da provare | 16 min |

## Ritocchi alla versione 2D

| N. | Richiesta | Tempo |
|---|---|---|
| 11, 13 | Ragnatela dietro il tronco; cartello con la freccia verso il bordo sinistro, poi spostato con più precisione | 11: 16 min · 13: 19 min |
| 12, 14, 15 | Lanciare il gioco, avvisare quando è su D:, dire dov'è l'eseguibile | 12: meno di 1 min · 15: meno di 1 min |
| 16 | John e Jack devono poter arrivare all'estremità sinistra | 13 min |

## Le versioni 3D e Rust

| N. | Richiesta | Tempo |
|---|---|---|
| 17 | Una nuova versione con grafica 3D e le stesse regole | 1 h 28 min |
| 18 | Una terza versione in Rust, senza Unity, con WebAssembly se utile | 1 h 15 min |
| 19, 20 | Paracadute che si apre e si chiude a terra; il «personaggio viola» OMG è in realtà un portone | 49 min |
| 21 | A che punto sei? | meno di 1 min |
| 22 | Telefono che non si collega, bevute poco chiare, diamanti dietro il muro, cubi da mischiare (solo Rust) | 23 min |

## Pubblicazione e Fire TV

| N. | Richiesta | Tempo |
|---|---|---|
| 23, 24 | Casse in primo piano mentre cadono; tutto su GitHub con un README; eseguibili solo per la versione Rust | 20 min |
| 25, 26 | APK per Fire TV, che funzioni anche con il controller Bluetooth | 23 min |
| 27, 28 | Cornice blu sull'oggetto selezionato; icona per i due eseguibili | 6 min |

## Rifiniture della versione Rust

| N. | Richiesta | Tempo |
|---|---|---|
| 29, 30 | Jack compare e scompare sfumando, QR sempre visibile, paracadute più fluido; commit e push | 14 min |
| 31, 32 | Modalità debug con i tasti numerici; un file `.bat` per avviarla | 10 min |
| 33 | Tasto per riavviare a fine gioco; il missile che non tornava più | 16 min |
| 34, 35, 36 | Missile attaccato all'astronave; tre musiche da proporre; scelta della «banda storta» | 34: 13 min · 36: 10 min |
| 37, 38 | Elenco dei tasti con lo 0, solo oggetti utili; commit e push | 37: 8 min · 38: meno di 1 min |

## I dieci quadri dai romanzi

| N. | Richiesta | Tempo |
|---|---|---|
| 39 | Dieci quadri nuovi, con nemici, oggetti, minigiochi, porte a tema e il risveglio di Little Nemo | 1 h 50 min |
| 40, 41, 42, 43 | Tasto M per vedere tutto il quadro; link al corso nel README; descrizioni, immagini e musiche; titolo «Jules Verne Adventures» | insieme al 39 |
| 44 | John e Jack in quadri diversi, prospettiva, testa di Nemo, più dettaglio e movimenti più precisi | 54 min |
| 45, 46, 47 | ESC per uscire e README anche in inglese; pubblicazione; allineamento dei due README | 45: 7 min · 46: 2 min · 47: meno di 1 min |
| 48, 49, 50, 51 | Mani sul foglio, un minigioco per quadro, quadri in salita, Mr ROB che usciva a sinistra, README e pubblicazione, fondale marino per Verne | 1 h 10 min |

---

# 2. Il diario delle decisioni

## Passo 1. Si può salvare?

*Prompt 1 · 5 min*

**Da capire.** Il progetto era in Unity 4.5, con scene e prefab in formato binario, e Unity non era installato. Prima di dire «sì» serviva sapere se i file erano integri.

**Come.** Ho scritto un piccolo lettore per il formato binario di Unity. Alla prima versione sbagliava a contare i campi di un nodo; corretto quello, ha letto 139 file su 139, con solo 4 riferimenti mancanti.

**Conclusione.** Migrazione possibile. La grafica si sarebbe convertita quasi da sola; il multiplayer andava riscritto, perché quel sistema di rete non esiste più in Unity.

**Scelta.** Passare da Unity 2017.4, abbastanza vecchia da leggere ancora interfaccia e rete del 2014, e lavorare sempre su copie. L'originale non è mai stato modificato.

## Passo 2. Due installazioni una sull'altra

*Prompt 2, 3 · 32 min*

**Errore mio.** Mentre il mio installer della 6.7 lavorava, anche Unity Hub la stava installando nella stessa cartella. Me ne sono accorto quando ho visto i file passare da 3.264 a 41 in dodici secondi. Avrei dovuto controllare prima. Nessun danno: l'editor finale era completo e si avviava.

## Passo 3. La migrazione

*Prompt 4 · 1 h 17 min*

**Falso colpevole.** L'apertura nella 6.7 sembrava bloccata. Ho chiuso Unity e ho dato la colpa ai pacchetti. Era sbagliato: un processo separato stava copiando migliaia di piccoli file su un disco esterno lento, e il mio controllo non lo guardava. Da lì in poi ho lavorato sul disco interno.

**Come verificare senza giocare.** Non posso sentire se un salto «è quello giusto». Ho quindi scritto test che simulano la tastiera e confrontato la scena, valore per valore, con quella del 2014. Così sono emersi due valori persi nella conversione, poi ripristinati.

## Passo 4. Jack torna in partita

*Prompt 5 · 59 min*

**Scelta cambiata in corsa.** Avevo annunciato Netcode for GameObjects. Provandolo ho visto che si portava dietro molti pacchetti inutili per questo gioco, e sono passato a Unity Transport.

**Prove.** Partita completa fra due eseguibili, poi con una rete simulata che ritarda e perde pacchetti, poi con Jack che entra tardi, esce e rientra.

**Difetti del 2014 trovati strada facendo.** Un'arma raccolta da uno finiva a entrambi, i diamanti nascevano doppi, il maiale mirava solo a John.

## Passo 5. Il QR che non c'era

*Prompt 6-8 · 1 h 18 min*

**Ricerca.** Nel codice nessuna traccia. Negli schizzi del 2014 c'era però `Level codes.png`, con codici da ottenere da McDonald's o Esselunga. Ho presentato l'idea dei codici sponsorizzati come ipotesi, non come fatto.

**Dal ricordo all'idea nuova.** Hai chiesto un QR per entrare in partita dal telefono. È il PC stesso a consegnare la pagina, quindi non serve Internet.

**Intoppi.**
- Il collegamento usato fra PC nel browser non esiste: serviva un'altra strada per la versione web.
- Il caricamento restava a zero, perché la pagina aspettava una risposta sullo schermo intero che poteva non arrivare mai.
- Il joystick non aveva mai funzionato, nemmeno nel 2014: il gioco leggeva solo la tastiera.

## Passo 6. L'audio che non si decodifica

*Prompt 9, 10 · 16 min*

**Non riprodotto.** Nei miei browser tutti i suoni si aprivano. L'ipotesi più probabile era che il tuo non leggesse il formato AAC, l'unico che Unity produce per il web.

**Scelta.** Invece di inseguire la causa esatta, una rete di sicurezza: se un suono viene rifiutato, la pagina carica l'MP3 originale. L'ho provata con un browser a cui facevo rifiutare l'AAC. Più tardi hai confermato: «Suono ok».

## Passo 7. Ragno, cartelli, bordo sinistro

*Prompt 11-16 · 48 min*

**Il perché dietro il sintomo.** Il cartello sembrava solo troppo basso; in realtà scivolava giù di mezza unità al secondo fino a sparire. Un altro cartello, «Try Up & Down», aveva lo stesso difetto al contrario: l'ho corretto insieme.

**Il bordo.** A fermare i personaggi era un muro invisibile, circa 8 unità prima della fine. L'ho spostato senza toglierlo, così non si cade di sotto.

**Un test sbagliato, non il gioco.** Dopo lo spostamento una prova falliva: cercava l'oggetto più a sinistra e trovava il muro al posto dei mattoni. Ho corretto la prova.

## Passo 8. La versione 3D

*Prompt 17 · 1 h 28 min*

**Principio.** Regole, fisica e rete restano quelle di prima; cambia solo ciò che si vede. Così i test già scritti potevano dire subito se avevo rotto qualcosa.

**Metodo.** Ho fotografato e misurato tutto il mondo 2D, poi costruito i modelli su quelle misure e confrontato le immagini.

**Errore di interpretazione.** Ho scambiato il portone OMG per un personaggio viola con due occhi. Erano le maniglie. Nel disegno originale la fessura fra le ante c'era: l'ho rifatto partendo da lì.

## Passo 9. Rust, senza Unity

*Prompt 18-21 · 1 h 56 min*

**Osservazione decisiva.** Nel gioco tutte le collisioni sono rettangoli. Bastava quindi una fisica piccola scritta apposta, senza un motore esterno.

**Fedeltà.** Unity è servito un'ultima volta per esportare i dati del livello e misurare salti e camminate. Le stesse mosse, ripetute in Rust, coincidevano al millesimo.

**Web.** Lo stesso codice diventa sia programma per PC sia WebAssembly per il telefono. Il risultato era un solo file da circa 9 MB al posto di una cartella intera.

**Intoppi.** Mancavano le ombre nel browser, per un formato che WebGL non accetta. Il paracadute ripartiva a ogni contatto con il suolo.

## Passo 10. Il telefono che non si collega

*Prompt 22 · 23 min*

**Ragionamento.** La causa poteva essere la rete o la pagina, e da qui non potevo vederla. Ho cercato i modi in cui l'ingresso poteva fallire e ne ho trovati due veri: la rete si spegneva se John partiva da solo, e un avviso copriva il pulsante PLAY JACK. Ho aggiunto anche il messaggio «Phone found», per distinguere i casi.

**Com'è finita.** Il motivo del tuo caso era il Wi-Fi spento. I due difetti però c'erano, e sono rimasti corretti.

## Passo 11. Pubblicare

*Prompt 23-28 · 42 min*

**Controllo prima di spedire.** Cercando dati personali è emerso che il compilatore ne lasciava uno nell'eseguibile. L'ho tolto prima di pubblicare. Da allora questa ricerca fa parte dei controlli prima di pubblicare un eseguibile nuovo.

**Un falso allarme.** Una prova di rete falliva subito prima del push. Era la porta ancora occupata da una partita lasciata aperta da me, non un difetto.

**Fire TV.** Hai scelto di fare a meno dell'emulatore. L'APK è quindi stato controllato solo con una modalità televisore sul PC, e lo dichiara anche il README.

## Passo 12. Le rifiniture

*Prompt 29-38 · 1 h 12 min*

**Jack che scompare.** Presa alla lettera, la richiesta avrebbe lasciato fuori dalla partita chi moriva giocando dal telefono. Ho scelto di farlo svanire e poi tornare al punto di partenza, e te l'ho segnalato.

**Il missile.** Due segnalazioni, una causa: il missile non azzerava la velocità fra un tiro e l'altro. Dopo 20-30 colpi andava così veloce da superare il bordo senza toccarlo. La stessa velocità residua lo teneva staccato dalla punta.

**Le musiche.** Non posso ascoltarle, quindi ho misurato intonazione, volumi e ripartenza, e ho lasciato a te il giudizio sul gusto.

**I tasti di debug.** Hai chiesto solo gli oggetti utili in quel quadro. Leggendo il codice, botte e ombrello lì non facevano nulla, quindi li ho tolti. Ho aggiunto l'invulnerabilità, che invece serve.

## Passo 13. Dieci quadri nuovi

*Prompt 39-43 · 1 h 50 min*

**Ordine di lavoro.** Prima il motore dei quadri, poi le mappe, poi i modelli, infine le musiche. L'idea chiave è stata un giocatore automatico che finisce ogni quadro usando soltanto i tasti: se arriva alla porta, il quadro è risolvibile.

**Interpretazione.** «Il vento tra i salici» era in elenco due volte: l'ho contato una.

**Il vero costo.** Le musiche hanno più che raddoppiato le dimensioni: l'exe è passato da circa 9 a 21 MB.

## Passo 14. Insieme ma in quadri diversi

*Prompt 44-47 · 1 h 4 min*

**La modifica più profonda.** Fino ad allora un solo computer portava avanti il mondo per entrambi. Ho deciso che, quando i due si separano, ciascuno porta avanti il proprio quadro, e che si riuniscono se si ritrovano nello stesso.

**La prospettiva.** I denti del gatto erano un caso di un problema generale: più personaggi stavano sulla stessa linea di John e Jack. Ho corretto tutti e aggiunto un test che controlla ogni quadro.

**Più precisi, misurando.** Per «movimenti più precisi» ho misurato quanto scivolano i piedi appoggiati a terra. Per John e Jack ora è zero. Allo stesso modo la testa di Nemo è controllata fotogramma per fotogramma.

## Passo 15. Il gioco sale davvero

*Prompt 48-51 · 1 h 10 min*

**Una parola da interpretare.** Hai scritto che i quadri si sviluppavano «essenzialmente in verticale», ma l'esempio della porta in alto a destra diceva il contrario. Ho letto «in orizzontale» e l'ho dichiarato subito.

**Mappe rifatte.** Tutti e dieci i quadri partono in basso a sinistra e finiscono in alto a destra. Il giocatore automatico ha trovato i difetti: scale da cui non si riusciva a scendere in cima, l'automobile che non saltava in salita, due quadri con gradini troppo alti.

**Minigiochi.** Ogni quadro ha una gabbia che si apre solo vincendo. Le casse ACME non portano più niente di indispensabile.

**Mr ROB.** I difetti erano due. Nella scelta casuale della direzione, un'opzione con probabilità zero poteva uscire lo stesso quando il numero estratto era proprio zero. Inoltre, quando il controllo passava da un computer all'altro, il robot riceveva un peso che non doveva avere. Li ho corretti e ho aggiunto un limite di sicurezza ai capi della sua strada. La vecchia regola falliva nella stessa prova in cui la nuova ha retto 60 partite.

**Il mare.** Il fondale ora cambia con l'altezza: fondo marino, superficie con le isole, cielo e spazio.

---

# Che cosa si nota a rileggere tutto

**Che cosa ha funzionato nei prompt**
- **Le segnalazioni concrete.** «Il missile non tornava sulla punta» o «i denti restano davanti a John» indicano che cosa si vede e quando: da lì alla causa il passo è breve.
- **I confini espliciti.** «Solo la versione Rust» e «le stesse regole e le stesse dinamiche» hanno evitato lavoro inutile e discussioni.
- **Le aggiunte in corsa.** 15 richieste su 51 sono arrivate mentre un lavoro era già in corso, e sono entrate in quel lavoro.

**I miei errori ricorrenti**
- **Fretta nella diagnosi.** Il «blocco» di Unity e la doppia installazione vengono da controlli fatti tardi.
- **Prove che sbagliano al posto del gioco.** Più di una volta il difetto era nel test: la porta occupata, il muro scambiato per i mattoni, due programmi avviati nello stesso istante.
- **Disegni letti male.** Il portone OMG è l'esempio più chiaro.

**Che cosa non è mai stato verificato da me**
- Il gioco su un Fire TV vero e con un gamepad vero.
- Il telefono vero con i quadri nuovi: hai confermato che si collega, ma prima che esistessero.
- Le musiche a orecchio.
- La difficoltà dei quadri per una persona: l'ha misurata solo il giocatore automatico.

---

# 3. I prompt per intero

Testo dei prompt, con i soli errori di battitura corretti. Accanto al numero c'è il tempo impiegato. Mancano solo le risposte ai tre riquadri di scelta, riportate alla fine.

**1** · *5 min*

> Nella cartella trovi un progetto di un videogioco 2D realizzato in Unity una dozzina di anni fa. Me lo esamini e mi fai una valutazione sulla possibilità che tu me lo migri alla versione di Unity più recente?

**2** · *23 min*

> Puoi installare tu Unity Hub, la 2017.4 LTS e la 6.7 LTS?

**3** · *9 min*

> Dovrebbe aver finito, puoi controllare?

**4** · *1 h 17 min*

> Ho attivato la vecchia versione

**5** · *59 min*

> Passa al multiplayer  
> Riscrivo la rete per far entrare Jack; il gioco singolo resta com'è

**6** · *3 min*

> Ricordo che c'era la generazione di un QR code, ma non ricordo per cosa, tu hai idea?

**7** · *1 h 15 min*

> Lascia perdere, mi sa che ricordavo male. A questo punto mi piacerebbe che fosse offerta la possibilità di inquadrare con lo smartphone, nella pagina di avvio, un QR code che permette di accedere ad una versione web del gioco (erogata dal gioco per PC stesso) e utilizzare il browser dello smartphone (con opportuni comandi touch sullo schermo al posto di una tastiera o di un joystick) per unirsi al gioco. Verifica anche che ci sia la possibilità di giocare sul PC con il joystick.

**8** · *meno di 1 min*

> A che punto sei?

**9** · *16 min*

> La versione browser mi segnala un problema sul formato di decodifica dei dati audio

**10** · *insieme al 9*

> Dove trovo l'exe da testare su C:?

**11** · *16 min*

> La tela a zig-zag sopra il ragno che sale e scende deve restare dietro il tronco dell'albero. La freccia del cartello "End of your world" deve indicare a sinistra

**12** · *meno di 1 min*

> Mi lanci il programma?

**13** · *19 min*

> Suono ok, ragnatela ok, il cartello con la freccia lo devi spostare un po' più a destra in modo che la punta punti il bordo sinistro della piattaforma di mattoni dove camminano i personaggi (è quella la fine del mondo per il gioco) e fallo un po' più in alto in modo che sia appena sotto la piattaforma dei personaggi

**14** · *insieme al 13*

> Avvisami quando è pronto su D:

**15** · *meno di 1 min*

> Dove trovo l'eseguibile sul D:?

**16** · *13 min*

> Fai in modo che John e Jack arrivino fino all'estremità sinistra della piattaforma? (dove è la fine del loro mondo?)

**17** · *1 h 28 min*

> Perfetto, funziona bene. Adesso ti chiedo di farmi una nuova versione oltre a questa in cui il gioco resta ancora un platform 2D con le stesse regole e le stesse dinamiche, ma la grafica, personaggi, oggetti, fondali, sono ridisegnati con grafica 3D. Puoi procedere?

**18** · *1 h 15 min*

> Ottimo, ti chiedo una terza versione: rifai la versione 3D senza utilizzare Unity né per il gioco PC, né per quello web, utilizza invece Rust e per la parte web valuta tu, considerando anche la possibilità di utilizzare un WebAssembly se utile.

**19** · *insieme al 18*

> Sto vedendo un difetto: quando la cassa ACME cade e tocca terra il paracadute continua a chiudersi e ad aprirsi

**20** · *49 min*

> In alto a destra tra le due colonne hai disegnato un personaggio viola con la scritta OMG e due occhi, si tratta di un errore presente in entrambe le versioni 3D, in realtà è un portone con la scritta OMG e le due maniglie

**21** · *meno di 1 min*

> A che punto sei?

**22** · *23 min*

> Non riesco a collegarmi con il telefono, il robot quando prende la lattina la deve bere e anche il personaggio quando prende la caraffa di birra, invece non si capisce bene cosa fanno. Quando il giocatore beve la birra passa dietro il muro, in questo caso non deve prendere i diamanti. I 9 cubi colorati in alto a destra, quando l'omino arriva, devono essere mischiati e il giocatore rimette i colori a posto (come dovrebbero mostrare le istruzioni) con un colore per ogni riga per completare il minigioco. Per adesso modifica solo la versione Rust.

**23** · *20 min*

> Ti confermo che il telefono funziona, errore mio, non avevo acceso il Wi-Fi del telefono. Mi sono accorto di un'altra imprecisione: le casse quando cadono devono stare in primo piano mentre cadono, al massimo le margherite delle piattaforme, quando atterrano, stanno davanti alle casse. Risolvi anche questo per il solo Rust, poi fai il commit e il push sul repository GitHub https://github.com/Explo-bot/Ramp di tutti e 3 i progetti aggiungendo un Readme.md ben scritto che descrive il progetto considerando che:  
> 
> Nel 2014, preso da un colpo di testa, ho deciso di frequentare il corso di "Online Game Design" in Unimi. Il corso mi ha portato alla realizzazione di un semplice platform 2D (visto a distanza di anni posso dire anche piuttosto bruttino) realizzato con Unity (allora alla versione 4.x). Il gioco, terminato il corso, era restato dimenticato sul mio hard disk.

**24** · *insieme al 23*

> Nel repository GitHub salva solo i file di progetto e tutto quanto necessario per ricostruire gli eseguibili, per la sola versione Rust salva anche gli eseguibili e puntali da README.md

**25** · *23 min*

> Al termine fai anche la versione APK che gira su Amazon Firestick TV e fai push anche di quella e aggiungila al readme. Il readme deve contenere la descrizione delle 3 versioni: la conversione dall'originale per Unity 4.x allo Unity attuale, la versione Unity modificata con grafica 3D e quella scritta in Rust che gira senza librerie Unity.

**26** · *insieme al 25*

> Il Fire TV ha un controller collegato al Bluetooth, quindi deve funzionare anche con quello

**27** · *6 min*

> Un'ultima modifica, anche in questo caso solo alle versioni Rust: negli oggetti posseduti in alto al centro dello schermo, quello selezionato bordalo di una cornice in un colore più visibile, tipo una tonalità di blu adatta a tutto il resto. Poi fai commit e push.

**28** · *insieme al 27*

> Ah ... e aggiungi un'icona adatta ai 2 eseguibili

**29** · *14 min*

> Da adesso in poi considera solo la versione Rust. Ti chiedo tre modifiche:  
> 1 - Jack non compare dall'inizio, ma solo quando il giocatore si connette, compare sfumando e una volta morto, dopo qualche secondo scompare sempre sfumando.  
> 2 - Se il gioco parte con John, il QR code deve comunque restare sempre in sovraimpressione nell'angolo in basso a destra.  
> 3 - Il paracadute che si chiude deve essere fatto in maniera più fluida con più fotogrammi.

**30** · *insieme al 29*

> Alla fine fai commit e push di tutto.

**31** · *10 min*

> Se l'exe viene lanciato con l'opzione debug allora il tasto 1 porta il giocatore al cubo, il tasto 2 lo porta alla piattaforma prima del maiale che lancia le frecce, il tasto 3 lo porta alla piattaforma dove ci sono gli invasori spaziali, il tasto 4 lo porta alla porta finale. Il tasto 5 aggiunge una moneta, il tasto 6 aggiunge un'astronave, il 7 aggiunge un sasso, il tasto 8 aggiunge una botte, il tasto 9 aggiunge un ombrello. Compila e fai commit e push

**32** · *insieme al 31*

> Nella cartella dell'exe mi aggiungi un bat che lo lancia con l'opzione debug? (fai commit e push anche di quello)

**33** · *16 min*

> Due segnalazioni: alla fine del gioco prevedi un tasto per riavviare e scrivilo a schermo. La fase in cui l'astronave spara agli invasori ha un baco: ad un certo punto non è stato più possibile sparare altri colpi con l'astronave (il missile non tornava sulla punta). Mi correggi, fai commit e push?

**34** · *13 min*

> Il missile deve essere attaccato all'astronave, non staccato sopra. Fammi questa correzione e poi proponimi 3 musiche alternative a quella già presente e dello stile giocoso adatto a questo videogioco.

**35** · *interrotto*

> La banda storta  
> La metto nel gioco, ricompilo exe e APK; commit e push dopo il tuo ok

**36** · *10 min*

> Scelgo la banda storta, mettila nel gioco, ricompila sia exe che apk, fai commit e push

**37** · *8 min*

> In modalità debug se si preme 0 mostra in sovraimpressione le opzioni dei tasti numerici, scompaiono premendo di nuovo 0. Prevedi tasti numerici solo per le posizioni dove trasportare e per gli oggetti che effettivamente servono in quel quadro. Al termine commit e push.

**38** · *meno di 1 min*

> Fai commit e push

**39** · *1 h 50 min*

> Mi aggiungi quadri successivi a questo con lo stesso stile, ma con personaggi e ambientazioni diversi ispirati ai seguenti romanzi:  
> 
> Alice nel Paese delle Meraviglie  
> Peter Pan e Wendy  
> Il meraviglioso mago di Oz  
> Le avventure di Pinocchio  
> Il libro della giungla  
> Il vento tra i salici  
> La storia di Peter Coniglio  
> Il vento tra i salici  
> 20.000 leghe sotto i mari + Dalla Terra alla Luna  
> Le avventure di Nils Holgersson  
> Little Nemo  
> 
> Ogni quadro deve avere piattaforme con nemici da superare, i pacchi ACME continuano a scendere dal cielo e contengono gli oggetti necessari ad andare avanti (es. chiavi, armi ...) oltre ad altri inutili però già presenti in altri quadri.  
> Prevedi qualche minigioco come nel quadro principale, non metterne però più di uno a quadro.  
> Nel passaggio da un quadro al successivo (attraverso una porta in stile ispirato al tema del quadro) perdi tutti gli oggetti. Se si muore si può decidere di ripartire dal quadro corrente oppure dall'inizio. Non si può tornare ai quadri precedenti (la porta per tornare indietro è bloccata). Little Nemo è quello finale e superata la porta si vede Little Nemo che precipita nel suo letto e si sveglia come nei fumetti classici.

**40** · *insieme al 39*

> Aggiungo che il tasto M deve permettere di switchare tra la visione globale di tutto il quadro e quelle standard del personaggio.

**41** · *insieme al 39*

> E nel readme fai in modo che 'online game design' punti a https://www.unimi.it/it/corsi/insegnamenti-dei-corsi-di-laurea/2026/online-game-design-0

**42** · *insieme al 39*

> Al termine aggiungi al readme la descrizione di ogni quadro mettendo un'immagine con tutto il quadro. Per il primo quadro il titolo deve ricordare che si ispira ad una sala giochi anni 80. Per ogni quadro successivo al primo fai una musichetta differente e giocosa ispirata al tema del quadro.

**43** · *insieme al 39*

> La schermata con 20.000 leghe sotto i mari e Dalla Terra alla Luna si deve intitolare "Jules Verne Adventures"

**44** · *54 min*

> Ho visto questi errori: quando Jack si inserisce nel gioco parte dal livello in cui si trovava John e questo va bene, però quando muore e riparte dal primo livello, John deve restare nel livello in cui era arrivato, stessa cosa a ruoli invertiti. Il gatto di Alice ha i denti che restano davanti a John o Jack, invece fai attenzione che ogni personaggio rispetti la prospettiva quando incrocia John o Jack. Nemo quando cade dal cielo sul letto la sua testa compenetra la spalliera del letto e questo è sbagliato. Vorrei che i personaggi e gli oggetti fossero più dettagliati e i loro movimenti più precisi.

**45** · *7 min*

> Mi fai il tasto ESC per uscire (inventa qualcosa per la versione apk) e aggiungilo al readme.md che ho rivisto in alcuni punti, fanne anche una versione in inglese che è quella di default.

**46** · *2 min*

> Sì, fai commit e push

**47** · *meno di 1 min*

> Ho modificato il readme in italiano, porti le modifiche sulla versione inglese e fai un commit e un push?

**48** · *1 h 10 min*

> Ottimo lavoro, ti chiedo però qualche modifica:  
> John e Jack, nel primo livello, quando impugnano le spiegazioni del gioco dei cubi colorati, le mani devono impugnare il foglio in maniera più realistica, sembra che lo attraversino. I quadri successivi mi piacerebbe che ognuno avesse un minigioco che permette di ottenere un oggetto essenziale per continuare (invece che riceverlo dagli scatoloni ACME). Inoltre il gioco si chiama Ramp perché immagina un avanzamento anche in verticale, invece i quadri che hai creato si sviluppano essenzialmente in verticale, mi fai questa modifica? (per esempio mi immagino la porta di uscita dal livello in alto a destra)

**49** · *insieme al 48*

> Aggiungo che durante una partita mi è capitato che Mr ROB uscisse dal lato sinistro invece di tornare indietro quando arrivato al limite della sua piattaforma.

**50** · *insieme al 48*

> Al termine aggiorna i due readme e fai commit e push.

**51** · *insieme al 48*

> Nelle avventure di Jules Verne il primo piano si svolge sott'acqua, puoi adeguare il paesaggio alle spalle mettendo un fondale marino al posto delle colline verdi?

## Le risposte ai riquadri di scelta

| Prompt | Domanda | Risposta |
|---|---|---|
| 7 | Scaricare il modulo web di Unity (1,2 GB)? | Sì, scarica e installa |
| 18 | Scaricare il supporto WebAssembly e le librerie Rust? | Sì, scarica |
| 25 | Scaricare gli strumenti Android e accettarne la licenza? | Sì, senza emulatore |
| 25 | Quale sistema ha il Fire TV? | Fire OS |
