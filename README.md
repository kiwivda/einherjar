<p align="center">
  <img src="ui/logo.png" width="96" alt="Einherjar" />
</p>

<h1 align="center">Einherjar — Gaming Mode</h1>

<p align="center"><i>Prima di giocare chiude il superfluo, dopo lo fa risorgere.</i></p>


App Windows portatile (Tauri 2 + Rust) che prima di giocare chiude processi e servizi non
essenziali e li rimette a posto dopo. Il nome viene dagli *einherjar*: i guerrieri caduti
scelti da Odino che ogni sera cadono a Valhalla e ogni mattina risorgono — come i processi
fra un *Kill 'em All* e un *Ripristino*.

## Schermate

| Easy | Advanced |
|---|---|
| ![Easy](docs/screenshots/easy.webp) | ![Advanced](docs/screenshots/advanced.webp) |

| Storia | Manuale |
|---|---|
| ![Storia](docs/screenshots/lore.webp) | ![Manuale](docs/screenshots/help.webp) |

| Anteprima e conferma (escludibile per la singola corsa) | «Perché questa voce?» |
|---|---|
| ![Anteprima](docs/screenshots/preview.webp) | ![Perché](docs/screenshots/why.webp) |

Prima di ogni Kill/Bench l'app mostra cosa chiuderà: puoi togliere la spunta alle voci da lasciare
attive solo per quella volta (servizi compresi) e confermare. Nella tabella Advanced il pulsante `?`
spiega in una riga perché una voce è in quella classe e cosa succederebbe adesso.

Riepilogo di una corsa Bench: RAM/VRAM prima → dopo, Streaming Guard e confronto con il Bench precedente:

![Riepilogo Bench](docs/screenshots/bench.webp)

Linguetta **Servizi** di Advanced (tabella dei servizi di Windows):

![Advanced Servizi](docs/screenshots/advanced_services.webp)

Onboarding al primo avvio (scelta dei programmi in evidenza, oppure salto esplicito):

![Onboarding](docs/screenshots/onboarding.webp)

Popup degli aggiornamenti (si apre cliccando il numero di versione; il pallino dorato segnala
quando una nuova release è disponibile):

![Aggiornamenti](docs/screenshots/update.webp)

### Le immagini della scheda Storia

Banner (con titolo sovraimpresso):

![Banner Storia](ui/lore/hero.webp)

Le tre tavole:

| I prescelti | La sala dei caduti | Alba e Ragnarök |
|---|---|---|
| ![I prescelti](ui/lore/01_choosing.webp) | ![La sala dei caduti](ui/lore/02_valhalla.webp) | ![Alba e Ragnarök](ui/lore/03_dawn.webp) |

**Manuale completo: [MANUAL.md](MANUAL.md)** (lo stesso testo è nella scheda *Manuale* dell'app).

## Cosa fa

- **Kill 'em All** — chiude app, servizi e strumenti di telemetria che non servono mentre giochi;
  Docker Desktop e WSL compresi (con attesa dello spegnimento e dei vmmem).
- **Streaming Guard** — se un client è collegato ad Apollo/Sunshine, il host di streaming non viene mai chiuso
  (acceso di default, Advanced → Azioni rapide).
- **Report RAM/VRAM** — riepilogo con RAM e VRAM libera prima → dopo (VRAM da `nvidia-smi` se presente).
- **Confronto benchmark** — ogni Bench è salvato (ultime 30 corse): il riepilogo confronta RAM/VRAM libera dopo,
  processi chiusi e tempo con la corsa precedente.
- **Anteprima** — prima di eseguire vedi l'elenco di ciò che verrebbe chiuso e puoi escludere singole
  voci per quella corsa soltanto; a fine corsa il riepilogo distingue riusciti, falliti, PID cambiati
  ed esclusi, con **Riprova**. Lo stato della sessione (Pronto / Gaming attivo / Bench attivo /
  Ripristino parziale) è sempre visibile in alto.
- **Bench 'em All** — come sopra, più i programmi marcati **Bench**: strumenti di misura integrati
  (Aquasuite, HWiNFO64, Afterburner/RTSS, PresentMon, GameInput) e quelli marcati da te in Advanced
  (il pulsante `Bench` nella colonna Regola).
- **Icone folklore di sfondo**: i tre pulsanti hanno un'illustrazione in stile woodcut (`ui/kill.webp`,
  `ui/bench.webp`, `ui/restore.webp`) come sfondo, sfumata da sinistra (trasparente, bianco e nero) a destra
  (visibile, a colori) con una velatura scura per lasciare leggibile il testo.
- **Ripristino** — riavvia i servizi fermi e riapre le app chiuse, dallo stato salvato in
  `state.json`. Idempotente, con esito per voce.
- **Dry run** — non tocca nulla, scrive solo il piano nel log.
- **Elevazione** — i servizi richiedono l'amministratore: il badge lo dice e il pulsante
  «Riavvia come amministratore» rilancia l'app con l'UAC.
- **Log JSONL** per ogni run e ogni ripristino (`%LOCALAPPDATA%\Einherjar\logs`).

## Interfaccia

- **Easy** — i tre pulsanti, la casella Dry run (Mjolnir) e la riga delle **Azioni rapide** (chip).
  Un solo verbo per tutti: **acceso = `Tieni aperto X`**, **spento = `Chiudi X`**.
  Tutti i controlli hanno un suggerimento al passaggio del mouse.
  - i 5 interruttori di base (NVIDIA Overlay, Hermes, Edge, Steam, Apollo/Sunshine)
    compaiono solo se il software è installato su questo PC (o se il valore è stato
    cambiato dal default);
  - **interruttori utente** scelti dall'utente (`chips` in `config.json`), clic per
    passare da «Tieni aperto» a «Chiudi» e ✕ per rimuoverli;
  - **`+ aggiungi`** per promuovere un programma (nome con autocompletamento) a interruttore,
    scegliendo se all'inizio va tenuto aperto o chiuso.
- **Aggiornamenti** — controllo all'avvio: pallino dorato sul numero di versione, popup con
  versione attuale / ultima release / note e pulsante «Aggiorna e riavvia» (scarica l'exe,
  sostituisce a processo chiuso, riavvia). Le impostazioni in `%APPDATA%\Einherjar` restano.
  Le release hanno `einherjar.exe.minisig` e l'aggiornamento in-app lo verifica (minisign) prima di
  installare. **Chi aggiorna da una versione ≤ 0.10.1** (il cui updater non controlla la firma) deve
  scaricare **una volta a mano** la release 1.0.x da [Releases](https://github.com/kiwivda/einherjar/releases/latest)
  e sostituire l'exe: l'aggiornamento automatico firmato vale dalla 0.11.0 in poi.
- **Servizi di Windows** — linguetta *Servizi* di Advanced: tabella (Servizio · Stato · PID · RAM (MB) · Descrizione · Regola, stesso ordine dei Programmi)
  dei servizi che Kill 'em All fermerebbe; `Tieni attivo` li esclude (`extra_keep_svc` nel config).
  Advanced ha due linguette: **Programmi** e **Servizi**. Il preset (`preset.rs`) aggiunge programmi
  sicuri (Teams, Skype, Slack, Zoom, Cortana, Dropbox, Solitaire…) e servizi (SysMain, Fax, WpnService…)
  alle liste del motore: nessuno deve flaggare nulla al primo avvio.
- **Cosa fa** — in Programmi e Servizi una colonna spiega in chiaro ogni voce (dizionario integrato IT/EN o
  descrizione dell'exe); tooltip col testo intero, ricerca anche per descrizione.
- **Advanced** — pannello **Azioni rapide** (5 caselle Mjolnir: martello alto = spento, abbassato = attivo),
  tabella dei processi (Chiudi · Tieni aperto · Gestito · Chiudi per Bench · Nuovo; le condizionali mostrano
  lo stato dato dai chip), filtro per classe, ordinamento cliccando le intestazioni (Nome · Classe · Proc ·
  RAM (MB) · Percorso), colonna **Regola** con Chiudi · Tieni aperto · Bench · ↺ reset, ricerca, servizi,
  «Ripercorri onboarding». I processi sconosciuti mettono un pallino sul tab Advanced + avviso nel footer
  (la scansione si rifà all'avvio e a ogni apertura di Advanced).
- **Storia** — il mito degli einherjar raccontato in tre tavole illustrate (IT/EN).
- **Manuale** — guida sintetica in-app (IT/EN): pulsanti, interruttori, classi, CLI, tutti i campi di `config.json`.
- **Advanced → Ripercorri onboarding** — riapre la scelta dei programmi in evidenza.
- **Onboarding** al primo avvio: benvenuto + scelta dei programmi da mettere in evidenza
  (si può esplicitamente saltare). Finché non è completato, il modale è bloccante.
- **Stato attivo** (gaming/bench non ancora ripristinato): la card *Ripristino* si accende
  in oro e mostra «ripristino in sospeso dal …».

## CLI (stesso exe, scriptabile)

    einherjar.exe gaming [--dry-run] [--json] [--keep-hermes] [--keep-edge]
                         [--kill-steam] [--keep-streaming] [--no-keep-overlay]
    einherjar.exe bench  [stesse opzioni]
    einherjar.exe restore [--dry-run] [--json]
    einherjar.exe audit [--json]        (alias: classify)
    einherjar.exe status                 (stato del sistema in JSON)
    einherjar.exe svc <nome> [state|start|stop]
    einherjar.exe --selftest [--print]
    einherjar.exe --version

## Build

Requisiti: toolchain Rust MSVC (`rustup`), Windows 11 (WebView2 già presente).
Il frontend è HTML/CSS/JS puro: nessun bundler, nessun npm.

    cd src-tauri
    cargo build --release
    cp target/release/einherjar.exe ../dist/einherjar.exe

`dist/` non è versionata: l'exe si ricompila dal sorgente.

## Dove stanno i dati

- Config: `%APPDATA%\Einherjar\config.json`
  (`lang`, `flags`, `extra_kill`, `extra_keep`, `extra_bench`, `extra_keep_svc`, `chips`, `onboarded`)
- Stato del ripristino: `%APPDATA%\Einherjar\state.json`
- Log: `%LOCALAPPDATA%\Einherjar\logs\{run,restore,dryrun}-*.jsonl`, `selftest.json`

## Struttura

    src-tauri/src/engine.rs   motore: regole, fasi, snapshot, ripristino, log
    src-tauri/src/rules.rs    liste compilate (da gaming-mode.ps1)
    src-tauri/src/sys.rs      Win32: processi, servizi, elevazione, lancia unelevated
    src-tauri/src/main.rs     CLI + comandi Tauri (async + spawn_blocking)
    ui/                       index.html, app.js, style.css, logo, lore/*.webp

## Note

- I comandi Tauri sono `async` + `spawn_blocking`: un comando sincrono bloccherebbe il
  thread della GUI (finestra bianca durante l'esecuzione).
- Il motore non tocca mai sé stesso: né i propri antenati, né i discendenti WebView2 della
  propria finestra (`skip-self` nel log).
- Le illustrazioni della tab Storia sono generate in locale (ComfyUI + FLUX.2 Klein).

## Licenza

MIT — vedi [LICENSE](LICENSE). Andrea Varetto ([kiwivda](https://github.com/kiwivda)).
