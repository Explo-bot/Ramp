# Ramp!: i prompt e il diario delle decisioni

[English](diary.md) | **Italiano** | [Torna al README](../README.it.md)

Come un gioco Unity del 2014 è diventato tre versioni moderne in tre giorni, dal 26 al 28 dicembre 2026.

Il documento ha tre parti:

1. **[I prompt in breve](#1-i-prompt-in-breve)**: le 51 richieste, raggruppate per fase.
2. **[Il diario delle decisioni](#2-il-diario-delle-decisioni)**: per ogni fase, che cosa andava capito, che cosa è stato scelto e perché, che cosa è andato storto.
3. **[I prompt originali](#3-i-prompt-originali)**: il testo esatto, con la data.

**Chi parla.** Racconta Claude Code, in prima persona; il «tu» è l'autore del gioco, che ha scritto i prompt.

**Da dove viene il diario.** È una ricostruzione, non la trascrizione del ragionamento interno di Claude. Si basa su ciò che è rimasto registrato nella sessione: i messaggi scritti durante il lavoro, i comandi eseguiti, i risultati delle prove e i commit. Dove una causa è rimasta solo un'ipotesi, c'è scritto.

## La storia in dieci righe

| Quando | Che cosa succede |
|---|---|
| 26/12, mattina | Valutazione del progetto Unity 4.5, installazione degli editor, migrazione a Unity 6.7 in giocatore singolo; poco dopo si gioca anche in due |
| 26/12, pomeriggio | Jack entra dal telefono con un codice QR; funziona il joystick; ritocchi a ragno, cartelli e bordo sinistro |
| 26/12, sera | Seconda versione, con grafica 3D |
| 26/12, sera | Terza versione, riscritta in Rust senza Unity |
| 26/12, fine giornata | Pubblicazione su GitHub, APK per Fire TV, icona |
| 27/12, mattina | Solo Rust: Jack che sfuma, modalità debug, riavvio, missile, musica nuova |
| 27/12, mattina | Dieci quadri nuovi ispirati ai romanzi |
| 27/12, pomeriggio | Quadri separati per John e Jack, prospettiva, modelli più dettagliati, ESC, README in due lingue |
| 28/12 | Quadri in salita, un minigioco per quadro, fondale marino |

---

# 1. I prompt in breve

I numeri rimandano ai testi originali in fondo.

## Recuperare il gioco del 2014

| N. | Richiesta |
|---|---|
| 1 | Esaminare il progetto Unity e valutare la migrazione alla versione più recente |
| 2 | Installare Unity Hub, 2017.4 LTS e 6.7 LTS |
| 3, 4 | Controllare l'installazione; la vecchia versione è stata attivata |
| 5 | Passare al multiplayer, lasciando com'è il gioco singolo |

## Telefono e joystick

| N. | Richiesta |
|---|---|
| 6 | A che cosa serviva il codice QR che ricordavi? |
| 7 | Un QR nella pagina iniziale per entrare in partita dal browser del telefono, con comandi touch; verificare il joystick su PC |
| 8 | A che punto sei? |
| 9, 10 | Errore di decodifica dell'audio nel browser; dov'è l'exe da provare |

## Ritocchi alla versione 2D

| N. | Richiesta |
|---|---|
| 11, 13 | Ragnatela dietro il tronco; cartello con la freccia verso il bordo sinistro, poi spostato con più precisione |
| 12, 14, 15 | Lanciare il gioco, avvisare quando è su D:, dire dov'è l'eseguibile |
| 16 | John e Jack devono poter arrivare all'estremità sinistra |

## Le versioni 3D e Rust

| N. | Richiesta |
|---|---|
| 17 | Una nuova versione con grafica 3D e le stesse regole |
| 18 | Una terza versione in Rust, senza Unity, con WebAssembly se utile |
| 19, 20 | Paracadute che si apre e si chiude a terra; il «personaggio viola» OMG è in realtà un portone |
| 21 | A che punto sei? |
| 22 | Telefono che non si collega, bevute poco chiare, diamanti dietro il muro, cubi da mischiare (solo Rust) |

## Pubblicazione e Fire TV

| N. | Richiesta |
|---|---|
| 23, 24 | Casse in primo piano mentre cadono; tutto su GitHub con un README; eseguibili solo per la versione Rust |
| 25, 26 | APK per Fire TV, che funzioni anche con il controller Bluetooth |
| 27, 28 | Cornice blu sull'oggetto selezionato; icona per i due eseguibili |

## Rifiniture della versione Rust

| N. | Richiesta |
|---|---|
| 29, 30 | Jack compare e scompare sfumando, QR sempre visibile, paracadute più fluido; commit e push |
| 31, 32 | Modalità debug con i tasti numerici; un file `.bat` per avviarla |
| 33 | Tasto per riavviare a fine gioco; il missile che non tornava più |
| 34, 35, 36 | Missile attaccato all'astronave; tre musiche da proporre; scelta della «banda storta» |
| 37, 38 | Elenco dei tasti con lo 0, solo oggetti utili; commit e push |

## I dieci quadri dai romanzi

| N. | Richiesta |
|---|---|
| 39 | Dieci quadri nuovi, con nemici, oggetti, minigiochi, porte a tema e il risveglio di Little Nemo |
| 40, 41, 42, 43 | Tasto M per vedere tutto il quadro; link al corso nel README; descrizioni, immagini e musiche; titolo «Jules Verne Adventures» |
| 44 | John e Jack in quadri diversi, prospettiva, testa di Nemo, più dettaglio e movimenti più precisi |
| 45, 46, 47 | ESC per uscire e README anche in inglese; pubblicazione; allineamento dei due README |
| 48, 49, 50, 51 | Mani sul foglio, un minigioco per quadro, quadri in salita, Mr ROB che usciva a sinistra, README e pubblicazione, fondale marino per Verne |

---

# 2. Il diario delle decisioni

## 26 dicembre. Si può salvare?

**Da capire.** Il progetto era in Unity 4.5, con scene e prefab in formato binario, e Unity non era installato. Prima di dire «sì» serviva sapere se i file erano integri.

**Come.** Ho scritto un piccolo lettore per il formato binario di Unity. Alla prima versione sbagliava a contare i campi di un nodo; corretto quello, ha letto 139 file su 139, con solo 4 riferimenti mancanti.

**Conclusione.** Migrazione possibile. La grafica si sarebbe convertita quasi da sola; il multiplayer andava riscritto, perché quel sistema di rete non esiste più in Unity.

**Scelta.** Passare da Unity 2017.4, abbastanza vecchia da leggere ancora interfaccia e rete del 2014, e lavorare sempre su copie. L'originale non è mai stato modificato.

## 26 dicembre. Due installazioni una sull'altra

**Errore mio.** Mentre il mio installer della 6.7 lavorava, anche Unity Hub la stava installando nella stessa cartella. Me ne sono accorto quando ho visto i file passare da 3.264 a 41 in dodici secondi. Avrei dovuto controllare prima. Nessun danno: l'editor finale era completo e si avviava.

## 26 dicembre. La migrazione

**Falso colpevole.** L'apertura nella 6.7 sembrava bloccata. Ho chiuso Unity e ho dato la colpa ai pacchetti. Era sbagliato: un processo separato stava copiando migliaia di piccoli file su un disco esterno lento, e il mio controllo non lo guardava. Da lì in poi ho lavorato sul disco interno.

**Come verificare senza giocare.** Non posso sentire se un salto «è quello giusto». Ho quindi scritto test che simulano la tastiera e confrontato la scena, valore per valore, con quella del 2014. Così sono emersi due valori persi nella conversione, poi ripristinati.

## 26 dicembre. Jack torna in partita

**Scelta cambiata in corsa.** Avevo annunciato Netcode for GameObjects. Provandolo ho visto che si portava dietro molti pacchetti inutili per questo gioco, e sono passato a Unity Transport.

**Prove.** Partita completa fra due eseguibili, poi con una rete simulata che ritarda e perde pacchetti, poi con Jack che entra tardi, esce e rientra.

**Difetti del 2014 trovati strada facendo.** Un'arma raccolta da uno finiva a entrambi, i diamanti nascevano doppi, il maiale mirava solo a John.

## 26 dicembre. Il QR che non c'era

**Ricerca.** Nel codice nessuna traccia. Negli schizzi di aprile 2014 c'era però `Level codes.png`, con codici da ottenere da McDonald's o Esselunga. Ho presentato l'idea dei codici sponsorizzati come ipotesi, non come fatto.

**Dal ricordo all'idea nuova.** Hai chiesto un QR per entrare in partita dal telefono. È il PC stesso a consegnare la pagina, quindi non serve Internet.

**Intoppi.**
- Il collegamento usato fra PC nel browser non esiste: serviva un'altra strada per la versione web.
- Il caricamento restava a zero, perché la pagina aspettava una risposta sullo schermo intero che poteva non arrivare mai.
- Il joystick non aveva mai funzionato, nemmeno nel 2014: il gioco leggeva solo la tastiera.

## 26 dicembre. L'audio che non si decodifica

**Non riprodotto.** Nei miei browser tutti i suoni si aprivano. L'ipotesi più probabile era che il tuo non leggesse il formato AAC, l'unico che Unity produce per il web.

**Scelta.** Invece di inseguire la causa esatta, una rete di sicurezza: se un suono viene rifiutato, la pagina carica l'MP3 originale. L'ho provata con un browser a cui facevo rifiutare l'AAC. Più tardi hai confermato: «Suono ok».

## 26 dicembre. Ragno, cartelli, bordo sinistro

**Il perché dietro il sintomo.** Il cartello sembrava solo troppo basso; in realtà scivolava giù di mezza unità al secondo fino a sparire. Un altro cartello, «Try Up & Down», aveva lo stesso difetto al contrario: l'ho corretto insieme.

**Il bordo.** A fermare i personaggi era un muro invisibile, circa 8 unità prima della fine. L'ho spostato senza toglierlo, così non si cade di sotto.

**Un test sbagliato, non il gioco.** Dopo lo spostamento una prova falliva: cercava l'oggetto più a sinistra e trovava il muro al posto dei mattoni. Ho corretto la prova.

## 26 dicembre. La versione 3D

**Principio.** Regole, fisica e rete restano quelle di prima; cambia solo ciò che si vede. Così i test già scritti potevano dire subito se avevo rotto qualcosa.

**Metodo.** Ho fotografato e misurato tutto il mondo 2D, poi costruito i modelli su quelle misure e confrontato le immagini.

**Errore di interpretazione.** Ho scambiato il portone OMG per un personaggio viola con due occhi. Erano le maniglie. Nel disegno originale la fessura fra le ante c'era: l'ho rifatto partendo da lì.

## 26 dicembre. Rust, senza Unity

**Osservazione decisiva.** Nel gioco tutte le collisioni sono rettangoli. Bastava quindi una fisica piccola scritta apposta, senza un motore esterno.

**Fedeltà.** Unity è servito un'ultima volta per esportare i dati del livello e misurare salti e camminate. Le stesse mosse, ripetute in Rust, coincidevano al millesimo.

**Web.** Lo stesso codice diventa sia programma per PC sia WebAssembly per il telefono. Il risultato era un solo file da circa 9 MB al posto di una cartella intera.

**Intoppi.** Mancavano le ombre nel browser, per un formato che WebGL non accetta. Il paracadute ripartiva a ogni contatto con il suolo.

## 26 dicembre. Il telefono che non si collega

**Ragionamento.** La causa poteva essere la rete o la pagina, e da qui non potevo vederla. Ho cercato i modi in cui l'ingresso poteva fallire e ne ho trovati due veri: la rete si spegneva se John partiva da solo, e un avviso copriva il pulsante PLAY JACK. Ho aggiunto anche il messaggio «Phone found», per distinguere i casi.

**Com'è finita.** Il motivo del tuo caso era il Wi-Fi spento. I due difetti però c'erano, e sono rimasti corretti.

## 26 dicembre. Pubblicare

**Controllo prima di spedire.** Cercando dati personali è emerso che il compilatore ne lasciava uno nell'eseguibile. L'ho tolto prima di pubblicare. Da allora questa ricerca fa parte dei controlli prima di pubblicare un eseguibile nuovo.

**Un falso allarme.** Una prova di rete falliva subito prima del push. Era la porta ancora occupata da una partita lasciata aperta da me, non un difetto.

**Fire TV.** Hai scelto di fare a meno dell'emulatore. L'APK è quindi stato controllato solo con una modalità televisore sul PC, e lo dichiara anche il README.

## 27 dicembre, mattina. Le rifiniture

**Jack che scompare.** Presa alla lettera, la richiesta avrebbe lasciato fuori dalla partita chi moriva giocando dal telefono. Ho scelto di farlo svanire e poi tornare al punto di partenza, e te l'ho segnalato.

**Il missile.** Due segnalazioni, una causa: il missile non azzerava la velocità fra un tiro e l'altro. Dopo 20-30 colpi andava così veloce da superare il bordo senza toccarlo. La stessa velocità residua lo teneva staccato dalla punta.

**Le musiche.** Non posso ascoltarle, quindi ho misurato intonazione, volumi e ripartenza, e ho lasciato a te il giudizio sul gusto.

**I tasti di debug.** Hai chiesto solo gli oggetti utili in quel quadro. Leggendo il codice, botte e ombrello lì non facevano nulla, quindi li ho tolti. Ho aggiunto l'invulnerabilità, che invece serve.

## 27 dicembre. Dieci quadri nuovi

**Ordine di lavoro.** Prima il motore dei quadri, poi le mappe, poi i modelli, infine le musiche. L'idea chiave è stata un giocatore automatico che finisce ogni quadro usando soltanto i tasti: se arriva alla porta, il quadro è risolvibile.

**Interpretazione.** «Il vento tra i salici» era in elenco due volte: l'ho contato una.

**Il vero costo.** Le musiche hanno più che raddoppiato le dimensioni: l'exe è passato da circa 9 a 21 MB.

## 27 dicembre. Insieme ma in quadri diversi

**La modifica più profonda.** Fino ad allora un solo computer portava avanti il mondo per entrambi. Ho deciso che, quando i due si separano, ciascuno porta avanti il proprio quadro, e che si riuniscono se si ritrovano nello stesso.

**La prospettiva.** I denti del gatto erano un caso di un problema generale: più personaggi stavano sulla stessa linea di John e Jack. Ho corretto tutti e aggiunto un test che controlla ogni quadro.

**Più precisi, misurando.** Per «movimenti più precisi» ho misurato quanto scivolano i piedi appoggiati a terra. Per John e Jack ora è zero. Allo stesso modo la testa di Nemo è controllata fotogramma per fotogramma.

## 28 dicembre. Il gioco sale davvero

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

# 3. I prompt originali

Testo esatto, refusi compresi. Mancano solo le risposte ai tre riquadri di scelta, riportate alla fine.

**1. 26/12**

> Nella cartella trovi un progetto di un videogioco 2D realizzato in Unity una dozzina di anni fa. Me lo esamini e mi fai una valutazione sulla possibilità che tu me lo migri alla versione di Unity più recente?

**2. 26/12**

> Puoi installare tu Unity Hub, la 2017.4 LTS e la 6.7 LTS

**3. 26/12**

> Dovrebbe aver finito, puoi controllare?

**4. 26/12**

> Ho attivato la vecchia versione

**5. 26/12**

> Passa al multiplayer  
> Riscrivo la rete per far entrare Jack; il gioco singolo resta com'è

**6. 26/12**

> RIcordo che c'era la generazione di un QR code, ma non ricordo epr cosa, tu hai idea?

**7. 26/12**

> Lascia perdere, mi sa che ricordavo male, a questo punto mi piacerebbe che fosse offerta la possibilità di inquadrare con lo smartphone nella pagina di avvio un qr code che permette di accedere ad una versione web del gioco (erogata dal gioco per PC stesso) e utilizzare il browser dello smartphone (con opportuni comandi touch sullo schermo al posto di una tastiera o fi un joystick) per unirsi al gioco. Verifica anche che ci sia la possibilità di giocare sul PC con il joystick.

**8. 26/12**

> A che punto sei?

**9. 26/12**

> LA versione browser mi segnala un problema sul formato di decodifica dei dati audio

**10. 26/12**

> Dove trovo l'exe da testare su C:?

**11. 26/12**

> La tela a zig-zag sopra il ragno che sale e scende deve restare dietro il tronco dell'albero. La freccia del cartello "End of your word" deve indicare a sinistra

**12. 26/12**

> MI lanci il programma?

**13. 26/12**

> Suono ok, ragnatela ok, il cartello con la freccia lo devi spostare un po' più a destra in modo che la punta punti il bordo sinistro della piattaforma di mattoni dove camminano i personaggi (è quella la fine del mondo per il gioco)e fallo un po' più in alto in modo che sia appena sotto la piattaforma dei personaggi

**14. 26/12**

> Avvisami quando è pronto su D:

**15. 26/12**

> Dove trovo l'eseguibile sul D:?

**16. 26/12**

> Fai in modo che john e jack arrivino fino all'stremità sinistra della piattaforma? (dove è la fine del loro mondo?)

**17. 26/12**

> Perfetto, funziona bene. Adesso ti chiedo di farmi una nuova versione oltre a questa in cui il gioco resta ancora un platform 2D con le stesse regole e le stesse dinamiche, ma la grafica, personaggi, oggetti, fondali, sono ridisegnati con grafica 3D. Puoi procedere?

**18. 26/12**

> Ottimo, ti chiedo una terza versione: rifai la versione 3D senza utilizzare Unity nè per il gioco PC, nè per quello web, utilizza invece Rust e per la parte web valuta tu, considerando anche la possibilità di utilizzare un web assembly se utile.

**19. 26/12**

> Sto vedendo un difetto: quando le casse ACME cade e tocca terra il paracadute continua a chiudersi e ad aprirsi

**20. 26/12**

> IN alto a destra tra le due colonne hai disegnato un personaggio viola con la scritta OMG e due occhi, si tratta di un errore presente in entrambe le versioni 3d, in realtà è un portone con la scritta OMG e le due maniglie

**21. 26/12**

> A che punto sei?

**22. 26/12**

> Non mi riesco a collegare con il telefono, il robot quando prende la lattina la deve bere e anche il personaggio quando prende la caraffa di birra, invece non si capisce bene cosa fanno. Quando il giocatore beve la birra passa dietro il muro, in questo caso non deve prendere i diamanti. I 9 cubi colorati in alto a destra, quando l'omino arriva devono essere mischiati e il giocatore rimette i colori a posto (come dovrebbero mostrare le istruzioni) con un colore per ogni riga per completare il minigioco. Per adeso modifica solo la versione Rust.

**23. 26/12**

> Ti confermo che il telefono funziona, errore mio, non avevo acceso il wifi del telefono. Mi sono accorto di un'altra imprecisione: le casse quando cadono devono stare in primo piano mentre cadono, al massimo le margherite delle piattaforme, quando atterrano, stanno davanti alle casse. Risolvi anche questo per il solo Rust, poi fai il commit e il push sul repository GitHub https://github.com/Explo-bot/Ramp di tutti e 3 progetti aggiungendo un Readme.md ben scritto che descrive il progetto considerando che:  
> 
> Nel 2014, preso da un colpo di testa, ho deciso di frequentare il corso di "Online Game Design" in Unimi. Il corso mi ha portato alla realizzazione di un semplice platform2D (visto a distanza di anni posso dire anche piuttosto bruttino) realizzato con UNity (allora alla versione 4.x). Il gioco, terminato il corso, era restato dimenticato sul mio hard disk.

**24. 26/12**

> Nel repository GitHub salva solo i file di progetto e tutto quanto necessario per ricostruire gli eseguibili, per la sola versione Rust salva anche gli eseguibili e puntali da README.md

**25. 26/12**

> AL termine fai anche la versione apk che gira su Amazon firestick TV e fai push anche di quella e aggiungila al readme. Il readme deve contenere la descrizioen delle 3 versioni: la conversione dall'originale per Unity 4.x alloUNity attuale, la versione UNity modificata con grafica 3d e quella scritta in Rust che gira senza librerie UNity.

**26. 26/12**

> Il Fire TV ha un controller collegato al bluetooth, quindi deve funzionare anche con quello

**27. 26/12**

> Una ultima modifica, anche in questo caso solo alle versioni Rust: negli oggetti posseduti in alto al centro dello schermo, quello selezionato bordalo di una cornice in un colore più visibile, tipo una tonalità di blu adatta a tutto il resto. Poi fai commit e push.

**28. 26/12**

> Ah ... e aggiungi una icona adatta ai 2 eseguibili

**29. 27/12**

> Da adesso in poi considera solo la versione Rust. Ti chiedo tre modifiche:  
> 1 - Jack non compare dall'inizio, ma solo quando il giocatore si connette, compare sfumando e una volta morto, dopo qualche secondo scompare sempre sfumando.  
> 2 - Se il gioco parte con John, il qr code deve comunque restare sempre in sovraimpressione nell'angolo in basso a destra.  
> 3 - il paracadute che si chiude deve essere fatto in maniera più fluida con più fotogrammi.

**30. 27/12**

> Alla fine fai commit e push di tutto.

**31. 27/12**

> Se l'exe viene lanciato con l'opzione debug allora il tasto 1 porta il giocatore al cubo, il tasto 2 lo porta alla piattaforma prima del maiale che lancia le frecce, il tasto 3 lo porta alla piattaforma dove ci sono gli invasori spaziali, il tasto 4 lo porta alla porta finale. il tasto 5 aggiunge una moneta, il tasto 6 aggiunge un'astronave, il 7 aggiunge un sasso, il tasto 8 aggiunge una botte, il tasto 9 aggiunge un ombrello. Compila e fai commit e push

**32. 27/12**

> Nella cartella dell'exe mi aggiungi un bat che lo lancia con l'opzione debug? (fai commit e push anche di quello)

**33. 27/12**

> DUe segnalazioni: alla fine del gioco previ un tasto pre riavviare e scrivilo a schermo. La fase in cui l'astronave spara agli invasori ha un baco: ad un certo punto non è stato più possibile sparare altri colpi con l'astronave (il missile non tornava sulla punta). MI correggi, fai comit e push?

**34. 27/12**

> Il missile deve essere attaccato all'astronave, non staccato sopra. Fammi questa correzione e poi proponimi 3 musiche alternative a quella già presente e dello stile stile giocoso adatta a questo videogioco.

**35. 27/12**

> La banda storta  
> La metto nel gioco, ricompilo exe e APK; commit e push dopo il tuo ok

**36. 27/12**

> Scelgo la banda storta, mettila nel gioco, ricompila sia exe che apk, fai commit e push

**37. 27/12**

> IN modalità debug se si preme 0 mostra i sovraimpressione le  opzioni dei tasti numerici, scompaiono premendo di nuovo 0. Prevedi tasti numerici solo per le posizioni dove trasportare e degli oggetti che effettivamente servono in quel quadro. Al termine commit e push.

**38. 27/12**

> Fai commit e push

**39. 27/12**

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
> 20.000 leghe sotto i mari + Dalla terra alla luna  
> Le avventure di Nils Holgersson  
> Little Nemo  
> 
> Ogni quadro deve avere piattaforme con nemici da superare, i pacchi acme continuano a scendere dal cielo e contengono gli oggetti necessari ad andare avanti (es. chiavi, armi ....) oltre ad altri inutili però già presenti in altri quadri.  
> Prevedi qualche mini gioco come nel quadro pricipale, non metterne però più di uno a quadro.  
> Nel apssaggio da ua quadro al successivo (attarverso una prota in stile ispirato al tema del quadro) perddi tutti gli oggetti. Se si muore si può decidere di ripartire dal quadro corrente oppure dall'inizio. Non si può tornare ai quadri precedenti (la prota per tornare indietro è bloccata). Little Nemo è quello finale e superata la porta si vede Little Nemo che precipita nel suo letto e si sveglia come nei fumetti classici.

**40. 27/12**

> Aggiungo che il tasto M deve permettere switchare tra la visione globale di tutto il quadro e quelle standard de personaggio.

**41. 27/12**

> E nel readme fai in modo che 'online game design' punti a https://www.unimi.it/it/corsi/insegnamenti-dei-corsi-di-laurea/2026/online-game-design-0

**42. 27/12**

> Al termine aggiungi al readme la descrizione di ogni quadro mettendo una immagine con tutto il quadro. Per il primo quadro il titolo deve ricordare che si ispira ad una sala giochi anni 80. Per ogni quadro successivo al primo fai una musichetta differente e giocosa ispirata al tema del quadro.

**43. 27/12**

> La schermata con 20.000 leghe sotto i mari e dalla terra alla luna si deve intitolare "Jules Verne Adventures"

**44. 27/12**

> Ho visto questi errori: quando jack si inserisce nel gioco parte dal livello in cui si trovava john e questo va bene, però quando nuore e riparte dal primo livello, john deve restare nel livello in cui era arrivato, stessa cosa a ruoli invertiti. Il gatto di Alice ha i denti che restano davanti a john o jack, invece fai attenzione che ogni personaggio rispetti la prospettiva quando incrocia john o jack. Nemo quando cade dal cielo sul letto la sua testa compenetra la spalliera del letto e questo è sbagliato. Vorrei che i personaggi e gli oggetti fossero più dettagliati e i loro movimenti più precisi.

**45. 27/12**

> MI fai il tasto ESC per uscire (inventa qualcosa per la versione apk) e aggiungilo al readme.md che ho rivisto in alcuni punti, fanne anche una versione in inglese che è quella di default.

**46. 27/12**

> Si, fai commit e push

**47. 27/12**

> Ho modificato il readme in italiano, porti le modifiche sulla versione inglese e fai un commit e n push?

**48. 28/12**

> Ottimo lavoro, ti chiedo però qualche modifica:  
> John e Jack, nel primo livello, quando impugnano le spiegazioni del gioco dei cubi colorati, le mani devono impugnare il foglio in maniera più realistica, sembra che lo attraversino. I quadri successivi mi piacerebbe che ognuno avesse un minigioco che permette di ottenere un oggetto essenziale per continuare (invece che riceverlo dagli scatoloni ACME). Inoltre il gioco si chiama Ramp perché immagina un avanzamento anche in verticale, invece i quadri che hai creato si sviluppano essenzialmente in verticale, mi fai questa modifica (per esempio mi immagino la porta di uscita dal livello in alto a destra)

**49. 28/12**

> Aggiungo che durante una partita mi è capitato che Mr Rob uscisse dal alto sinistro invece di tornare indietro quando arrivato al limite della sua piattaforma.

**50. 28/12**

> Al termine aggiorna i due readme e fai commit e push.

**51. 28/12**

> Nelle avventure di Jules Verne il primo piano si svolge sott'acqua, puoi adeguare il paesaggio alle spalle mettendo un fonale marino al posto delle colline verde?

## Le risposte ai riquadri di scelta

| Quando | Domanda | Risposta |
|---|---|---|
| 26/12 | Scaricare il modulo web di Unity (1,2 GB)? | Sì, scarica e installa |
| 26/12 | Scaricare il supporto WebAssembly e le librerie Rust? | Sì, scarica |
| 26/12 | Scaricare gli strumenti Android e accettarne la licenza? | Sì, senza emulatore |
| 26/12 | Quale sistema ha il Fire TV? | Fire OS |
