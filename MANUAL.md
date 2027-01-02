# Manuale Einherjar

Einherjar (antico norreno: *coloro che combattono da soli*) è un'app Windows **portatile** che prima di giocare chiude processi e servizi non essenziali e dopo li rimette a posto — come gli einherjar, che a Valhalla cadono ogni sera e risorgono ogni mattina.

## Avvio e permessi

- Doppio clic su `einherjar.exe` (nessuna installazione, ~4,6 MB).
- Il badge in alto dice **Amministratore** o **Non amministratore**. Senza privilegi: le app si chiudono, i **servizi di Windows no** → compare il pulsante **«Riavvia come amministratore»** (UAC).
- Al primo avvio parte l'**onboarding** bloccante: benvenuto + scelta dei programmi da mettere in evidenza (si può esplicitamente saltare). Per rivederlo: **Advanced → Ripercorri onboarding**, oppure `"onboarded": false` nel config.

## Le tre schede

| Scheda | Cosa ci trovi |
|---|---|
| **Easy** | Kill 'em All · Bench 'em All · Ripristino · Dry run · riga delle Azioni rapide |
| **Advanced** | I 5 interruttori di base, ricerca, tabella dei processi con regola per riga, numero di servizi che verrebbero fermati, «Ripercorri onboarding» |
| **Storia** | Il mito degli einherjar in tre tavole illustrate (IT/EN) |
| **?** | Questo manuale |

### I tre pulsanti

- **Kill 'em All (Gaming)** — chiude app e servizi non necessari: browser, telemetria, stampa, telefono, update, telemetria Intel/NVIDIA, VM; spegne Docker Desktop (`--quit`) e WSL (`wsl --shutdown`) con attesa; chiude Hermes (gateway + desktop) se l'interruttore «Tieni Hermes» è off. Salva app e servizi in `state.json`.
- **Bench 'em All** — come Kill 'em All, più i programmi marcati **Bench**: gli strumenti di misura integrati (Aquasuite, HWiNFO64, MSI Afterburner + RTSS + RTSSHooksLoader64, PresentMon, overlay/servizi NV display, GameInput) **e** quelli che marchi tu con il pulsante `Bench` nella colonna Regola di Advanced (`extra_bench` nel config). Un nome marcato Bench **non** viene toccato da Kill 'em All: si chiude solo con Bench 'em All, e il Ripristino lo riapre. Serve per benchmark puliti.
- **Ripristino** — rilegge `state.json`, riavvia i servizi fermati e riapre le app chiuse (con il token utente, non elevato), poi Docker Desktop e Hermes gateway + desktop. WSL resta spento. Se la card è bordata d'oro c'è un ripristino in sospeso (data indicata sotto il titolo).
- **Dry run** — non chiude nulla: scrive solo il piano nel log.

### Azioni rapide (chip della schermata Easy)

Le stesse 5 voci di base stanno in Advanced nel pannello **Azioni rapide**. Ogni chip risponde a una domanda sola: **in gaming lo tengo aperto o lo chiudo?** Acceso = **`Tieni aperto X`**, spento = **`Chiudi X`**. Lo stato vive in `config.json`: acceso → `extra_keep` (o flag di keep), spento → `extra_kill` (o flag di kill).

| All'avvio (default) | Stato | Effetto |
|---|---|---|
| `Tieni aperto NVIDIA Overlay` | **acceso** | non chiude l'overlay NVIDIA (serve a ShadowPlay) |
| `Chiudi Hermes` | spento | chiude Hermes gateway + desktop |
| `Chiudi Edge` | spento | chiude Microsoft Edge |
| `Tieni aperto Steam` | **acceso** | non chiude Steam (di default restano anche Steam Web Helper e Ubisoft Connect) |
| `Chiudi Apollo/Sunshine` | spento | ferma Apollo/Sunshine e chiude `encoderserver` |

- I 5 interruttori base compaiono **solo se quel software è installato** su quel PC (rilevamento su file/servizi); un flag cambiato dal default resta comunque visibile.
- **Chip utente** (`chips`): `Tieni aperto obs64` oppure `Chiudi obs64`. Clic = passa da «Tieni aperto» a «Chiudi» e viceversa; `✕` = rimuove interruttore e regola.
- **`+ aggiungi`**: scrivi il nome del processo (autocompletamento dai processi in esecuzione) e scegli **Chiudi** o **Tieni aperto** → diventa un chip.
- Le regole create dalla tabella Advanced senza promuoverle compaiono come chip `Tieni aperto nome` / `Chiudi nome` con `✕`.

### Advanced: la tabella dei processi

| Colonna | Significato |
|---|---|
| Nome | nome del processo (senza `.exe`, minuscolo) |
| Classe | vedi tabella sotto (col passaggio del mouse sul badge compare il suggerimento) |
| Proc / MB | istanze e RAM occupata |
| Percorso | exe del processo |
| Regola | quattro comandi per riga: `Chiudi` → nome in `extra_kill`; `Tieni aperto` → in `extra_keep`; `Bench` → in `extra_bench` (si chiude **solo** in Bench 'em All, evidenziato in azzurro); cerchio `↺` = reset (toglie la regola, torna al default). La regola attiva è in oro; il cerchio `↺` si accende quando una regola c'è |

### Amministratore, Apollo/Sunshine e diagnostica

- **Fermare i servizi richiede i privilegi di amministratore.** Senza elevazione il motore non tenta 49 fermate
  (una riga `svc-skip` con `reason: no-admin` e il conteggio `would`), e il risultato della corsa mostra l'avviso
  «Senza diritti di amministratore: i servizi di Windows NON sono stati fermati». Si risolve con «Riavvia come
  amministratore» (badge in alto).
- **Apollo/Sunshine** (host di streaming) è `sunshine.exe` + `sunshinesvc.exe` come processi e `ApolloService`
  come servizio; gira come SYSTEM. Con «Tieni Apollo/Sunshine» spento viene chiuso tutto (processi in sessione 1
  e servizio); con il flag acceso resta intatto. Se un processo non si chiude il log ha `kill-fail` (tipico di
  SYSTEM senza amministratore).
- **Sessione dei processi**: Einherjar la legge con WTS (`WTSEnumerateProcessesEx`) e poi `ProcessIdToSessionId`:
  i processi di proprietà di SYSTEM non finiscono più in «sessione sconosciuta» (prima venivano esclusi dalla
  tabella e dalla chiusura).
- Comandi di diagnostica: `einherjar.exe ps [testo]` (processi con sessione/PID), `einherjar.exe svc table`
  (JSON della tabella servizi), `einherjar.exe audit --json`.

### Regole di sicurezza attive (dalla 0.10.1)

- **Processi intoccabili**: `NEVER_KILL` + `DENY_NAMES` sono controllati prima di ogni regola (anche `extra_kill`, anche in
  Bench). `extra_keep` vince sempre (anche in Bench). `sanitize_config()` ripulisce nomi protetti, doppioni e chip incoerenti.
- **Servizi protetti**: nome esatto o pattern con `*` (`aqua*`, `nvcontainer*`, `nvdisplay*`, `tailscale*`), non piu'
  confronto per sottostringa. `SensorService`, `SensorDataService`, `SensrSvc` sono fermati come previsto dal preset.
- **Avvio di eseguibili**: percorsi di sistema da `GetSystemDirectoryW` (wsl, wscript, curl, powershell); Docker solo da
  `%ProgramFiles%\Docker\Docker\Docker Desktop.exe`. Il ripristino delle app con privilegi elevati usa il token di
  explorer.exe (`CreateProcessWithTokenW`), non piu' un `.cmd` in `%TEMP%`.
- **Link aperti**: `open_url` accetta solo `https://github.com/kiwivda/einherjar…` e usa `ShellExecuteW`.
- **Aggiornamenti**: si riscarica sempre l'exe (nessuna cache riusata), URL solo github.com; la verifica della firma minisign arriva con la 0.11.0 (vedi sotto).
- **Azioni rapide nuove**: «Chiudi Docker Desktop» e «Spegni WSL» (default accesi).


### Firma, stato e lock (dalla 0.11.0)

- **Release firmate (minisign)**: ogni release ha `einherjar.exe` e `einherjar.exe.minisig`. L'app verifica la firma con
  la chiave pubblica incorporata prima di installare; senza firma valida l'aggiornamento si rifiuta. Per controllare a
  mano: `einherjar.exe verify einherjar.exe` (oppure `minisign -Vm einherjar.exe -P RWQmB1as6GGd9V7OyyFN0qR1P9GSKMLMel6mNSkiM25nF0Ux9jmE/2Jp`).
- **Aggiornamento con rollback**: se il nuovo exe non parte, lo script rimette il file precedente (`.old`) e riavvia.
- **Da versioni ≤ 0.10.1**: l'updater di quelle versioni non verifica la firma. Per passare alle release firmate
  scarica **una volta a mano** `einherjar.exe` (e `einherjar.exe.minisig`) dal Releases e sostituisci l'exe: dalla
  0.11.0 in poi l'aggiornamento in-app è firmato e verificato.
- **Stato atomico**: `state.json` viene scritto dopo ogni azione con copia `.bak`; se un ripristino non riesce del tutto
  lo stato resta attivo con le sole voci mancanti (ripristino parziale) e si può riprovare.
- **Un'operazione alla volta**: un lock in `%LOCALAPPDATA%\Einherjar\run.lock` impedisce run/ripristini contemporanei
  da GUI e CLI (`operazione gia' in corso (PID n)`, uscita CLI 3).
- **Config protetta**: limiti su nomi e chip; `config.json` illeggibile viene copiato in `config.json.bak` e l'app parte
  con i valori predefiniti mostrando l'avviso.


### Processi, servizi, log (dalla 0.12.0)

- **Identità verificata**: prima di chiudere un processo Einherjar controlla creation time e percorso con lo stesso
  handle che usa per terminarlo; se nel frattempo il PID è passato a un altro processo lo segnala come
  `target-changed` e non lo tocca. Anche la chiusura gentile (WM_CLOSE) fa lo stesso controllo.
- **Stop servizi verificato**: ogni fermata passa da SCM con esito esplicito (`stopped`, `already-stopped`,
  `svc-not-found`, `access-denied`, `cannot-stop`, `stop-timeout`, `dependent-running`, `failed`) e attesa con timeout;
  nel log trovi `svc-result` per ognuno e `svc-fail` con il motivo.
- **Log**: di default niente command line (solo percorso). In Advanced puoi attivare «Logga la command line completa»:
  password, token, chiavi API e credenziali negli URL vengono sempre mascherati. I log oltre 30 giorni o oltre 10 MB
  totali vengono ruotati automaticamente.
- **CLI**: `einherjar.exe --help` elenca comandi e codici di uscita (0 ok, 1 errore, 2 uso, 3 lock occupato,
  5 ripristino parziale); `einherjar.exe ps --json --session 1 --sort mem --name chrome` per ispezionare i processi.


### Anteprima, stato, accessibilità (dalla 0.13.0)

- **Anteprima e conferma**: cliccando Kill 'em All o Bench 'em All (senza Dry run) si apre l'anteprima di ciò che
  verrebbe chiuso (programmi, servizi, azioni Docker/WSL/Hermes). Ogni riga ha una casella: toglierla esclude quella voce
  **solo per questa esecuzione** (il servizio non viene fermato, il programma non viene chiuso). Il riepilogo in alto
  conta i processi e i servizi selezionati; «Esegui» parte, la X chiude senza fare nulla. Da CLI: `--exclude nome,nome`.
- **Stato sessione** (badge in alto): Pronto · Gaming attivo · Bench attivo · Ripristino parziale.
- **«Perché questa voce?»**: il pulsante `?` accanto alla classe, in Advanced, dice in una riga il motivo della
  classificazione (regola utente, lista integrata, denylist, gestito, nuovo…) e cosa succederebbe adesso.
- **Riepilogo**: oltre a processi/RAM/tempo mostra Falliti, PID cambiati, Esclusi e Servizi non fermati; il pulsante
  **Riprova** riesegue la stessa modalità. Nel ripristino parziale le note sono tradotte (es. «ancora fermo»,
  «file non trovato»).
- **Accessibilità**: testo minimo 12 px, `Esc` chiude anteprima/aggiornamenti/perché (non l'onboarding obbligatorio),
  focus visibile su pulsanti e campi, ruoli ARIA sulle finestre modali, stato in `aria-live`, aggiornamento delle
  statistiche solo a finestra visibile.


### Streaming Guard, VRAM, confronto Bench (dalla 1.0.0)

- **Streaming Guard** (Advanced → Azioni rapide, acceso di default): se un client è collegato al host di streaming
  (Apollo/Sunshine; connessione TCP attiva sulle porte 47984–48010), Kill e Bench non chiudono il host né il suo
  servizio, qualunque sia l'impostazione «Tieni aperto Apollo/Sunshine». L'anteprima avvisa («Streaming Guard attivo»)
  e nel log compare `skip-guard`.
- **VRAM**: prima e dopo la corsa Einherjar legge la memoria GPU da `nvidia-smi`; il riepilogo mostra VRAM libera
  prima → dopo e il totale (se nvidia-smi manca, la riga non compare).
- **Confronto benchmark**: ogni Bench (non dry-run) è salvato in `%APPDATA%\Einherjar\bench-runs.json` (ultime 30 corse).
  Il riepilogo di un Bench mostra il confronto con la corsa precedente: RAM libera dopo, VRAM libera dopo, processi
  chiusi e tempo, con il delta. La prima corsa diventa il riferimento. Da CLI: `einherjar.exe history`.
- **Nessun profilo extra**: le modalità restano due, Gaming e Bench; nessun avvio automatico legato ai giochi.


### «Cosa fa» — spiegazioni in chiaro (dalla 1.1.0)

- Nella tabella **Programmi** (dopo Percorso) e in **Servizi** (al posto della vecchia Descrizione) c'è la colonna
  **Cosa fa**: una frase che dice a cosa serve quella voce.
- Da dove viene: dizionario integrato IT/EN (`desc.rs`) per i nomi noti — liste del motore, strumenti di misura,
  processi di sistema, servizi di Windows, prefissi per i servizi per utente (`cbdhsvc_105d64` ecc.); per gli altri
  programmi la descrizione dell'exe letta dalle risorse di versione (`FileDescription`); per gli altri servizi il nome
  visualizzato di Windows.
- Testo intero nel tooltip della cella; la **ricerca** trova anche per descrizione («telemetria» → DiagTrack, dptftcs);
  il pannello **?** mostra «Cosa fa»; nell'anteprima ogni riga ha la descrizione nel tooltip. Colonna ordinabile.

### Advanced: due linguette — Programmi e Servizi

In cima alla scheda Advanced ci sono due linguette:

- **Programmi** — il pannello Azioni rapide (5 caselle Mjolnir), ricerca, contatori di classe e la tabella dei processi con la colonna Regola (`Chiudi` · `Tieni aperto` · `Bench` · `↺`).
- **Servizi** — la tabella dei servizi di Windows che Kill 'em All fermerebbe, con le stesse colonne nell'ordine dei Programmi: **Servizio** · **Stato** (in esecuzione / fermo) · **PID** (processo che ospita il servizio, «—» se fermo) · **RAM (MB)** (memoria di quel processo) · **Descrizione** · **Regola**.

Filtro (`Tutti / in esecuzione / Da fermare / tenuti attivi / fermo / Solo Bench`) e ordinamento cliccando le intestazioni Servizio · Descrizione · Stato · Regola. Nella tabella Programmi il filtro è per classe e si ordina cliccando Nome · Classe · Proc · **RAM (MB)** (memoria totale dei processi con quel nome) · Percorso.

Nella colonna Regola dei servizi: `Ferma` è il default (evidenziato), `Tieni attivo` esclude il servizio (`extra_keep_svc` nel config: il motore lo salta con log `svc-keep`), il cerchio `↺` riporta al default. Il contatore in alto («servizi da fermare: N · K tenuti attivi») conta solo i servizi accesi e non tenuti; i servizi solo-Bench portano il badge **Bench**. C'è anche la ricerca dei servizi.

**Preset:** oltre alle liste del motore (`rules.rs`, fotografia del .ps1) il programma aggiunge `src-tauri/src/preset.rs`:

- `SAFE_APPS` — programmi di contorno sicuri da chiudere in gaming se presenti: Teams (`teams`, `ms-teams`, `msteams`), Skype (`skype`, `skypehost`), Slack, Zoom, Cortana/SearchApp, PeopleExperienceHost, YourPhone, aggiornatori Adobe/Acrobat/iTunes/Java, Office Click-to-Run, Dropbox/Google Drive, giochi preinstallati (Solitaire, Candy Crush, app Xbox). Restano fuori Discord, Spotify, launcher e utility di periferica.
- `SAFE_SERVICES` — servizi in più: SysMain, Fax, WalletService, RemoteRegistry, TermService/SessionEnv/UmRdpService, TabletInputService, wisvc, SCPolicySvc, ScDeviceEnum, WPCSvc, SensorService/SensorDataService/SensrSvc, workfolderssvc, MSiSCSI, seclogon, WpnService, WpnUserSvc*, BcastDVRUserService*.

Tutto è reversibile: il Ripristino riapre le app chiuse, Advanced → Servizi riattiva un servizio, Advanced → Programmi cambia la regola di un processo.

#### Le classi (chip della colonna Classe)

| Classe | Cosa vuol dire |
|---|---|
| **Chiudi** | in lista nera o in `extra_kill`: viene chiuso da Kill 'em All |
| **Condizionale** | dipende da un'azione rapida: Edge, Overlay NVIDIA, Steam, Apollo/Sunshine (`encoderserver`). In tabella **non** compare la parola «Condizionale»: compare lo stato attuale, **Tieni aperto** o **Chiudi**, deciso dai chip |
| **Tieni aperto** | protetto: in `extra_keep`, nella deny-list di sistema o fra i nomi noti (svchost, explorer, dwm…). Non viene toccato |
| **Gestito** | lo chiude una fase dedicata del motore — albero Hermes (`hermes`, `node`, `python`, `uv`…), Docker Desktop, WSL, script — e **non** viene riaperto dal Ripristino |
| **Chiudi per Bench** | marcato Bench: strumenti di misura integrati (Aquasuite, HWiNFO64, Afterburner/RTSS, PresentMon, GameInput) **oppure** scelti da te con `Bench` in Regola (`extra_bench`). Resta in Kill 'em All, si chiude solo in Bench 'em All; lo riapre il Ripristino |
| **Nuovo** | sconosciuto a Einherjar: non viene toccato finché non gli dai una regola (Chiudi / Tieni aperto) o lo promuovi a chip |

**Gestito ≠ Condizionale.** Il *condizionale* decide con te: se l'interruttore dice «Tieni aperto» resta, altrimenti si chiude. Il *gestito* invece si chiude con una procedura del motore (kill dell'albero di processo, spegnimento Docker/WSL) e il Ripristino non lo riapre da solo: o lo riavvii tu, o riparte alla riaccensione.

I tre contatori in alto (`8 chiudi · 28 tieni aperti · 1 nuovi`) contano le righe per classe principale.

**Caselle Mjolnir** (pannello Azioni rapide): il martello è **alto** quando l'azione è spenta e **abbassato** (con bagliore) quando è attiva. **Suggerimenti**: passando il mouse su pulsanti, chip, badge di classe, caselle e voci di regola compare un popup in una riga (max 10 parole).

**Scansione dei processi**: non c'è un pulsante «rescan» separato perché l'inventario si rifà da solo — all'avvio dell'app e **ogni volta che apri Advanced** (più il pulsante **Aggiorna**) Einherjar rilegge i processi in esecuzione e li riclassifica; se trova processi sconosciuti (`nuovo`) compare un **pallino sul tab Advanced** e il messaggio in basso «N nuovi programmi sconosciuti — vedi Advanced». «Ripercorri onboarding» te li ripropone da scegliere (Chiudi / Tieni aperto / Chiudi per Bench).

La ricerca filtra per nome. «Ripercorri onboarding» riapre la scelta dei programmi in evidenza.

## CLI (lo stesso exe, scriptabile)

```
einherjar.exe gaming  [--dry-run] [--json] [--keep-hermes] [--keep-edge]
                      [--kill-steam] [--keep-streaming] [--no-keep-overlay]
einherjar.exe bench   [stesse opzioni]
einherjar.exe restore [--dry-run] [--json]
einherjar.exe audit   [--json]            alias: classify
einherjar.exe status                      stato del sistema in JSON
einherjar.exe svc <nome> [state|start|stop]
einherjar.exe check-update              JSON: versione attuale, ultima release, note
einherjar.exe upd-download              scarica l'exe dell'ultima release in updates/
einherjar.exe upd-apply                 scarica e lancia lo script di sostituzione + riavvio
einherjar.exe --selftest [--print]
einherjar.exe --version
```

- `--dry-run`: piano senza effetti. `--json`: output JSON (uno solo, per script).
- I flag CLI valgono **solo per quella esecuzione**; la configurazione permanente sta in `config.json`.
- Un sottocomando sconosciuto apre la GUI (non dà errore): nei propri script usare solo quelli elencati.
- `--keep-hermes` è prudente quando il comando parte da un terminale Hermes (la sessione stessa verrebbe chiusa).

## Aggiornamenti

All'avvio Einherjar interroga le release GitHub di `kiwivda/einherjar` (endpoint `releases/latest`, tramite `curl.exe`, nessuna dipendenza HTTP aggiunta). Se la release ha una versione SemVer più alta:

- il numero di versione in basso a destra prende un **pallino dorato** pulsante (attributo `title` aggiornato: «Aggiornamento disponibile: vX.Y.Z»);
- cliccando il numero si apre il popup **Aggiornamenti**: *Versione attuale*, *Ultima release*, note della release, promemoria che le impostazioni restano;
- **Aggiorna e riavvia**: scarica l'asset `einherjar.exe` in `%LOCALAPPDATA%\Einherjar\updates\einherjar-<ver>.exe` (controlla che sia un PE, `MZ`), scrive `apply-update.ps1` nella stessa cartella e lo lancia nascosto: lo script aspetta l'uscita del processo (max 30 s), salva l'exe corrente come `einherjar.exe.old`, copia il nuovo, riparte e cancella script e download. L'app esce (`exit_now`). Esito in `%LOCALAPPDATA%\Einherjar\updates\apply.log`.
- **Se la cartella dell'exe non è scrivibile** (es. `C:\Program Files`) l'app lo dice subito e suggerisce di scaricare a mano dalla pagina della release.
- **Impostazioni**: `config.json` e `state.json` stanno in `%APPDATA%\Einherjar`, i log in `%LOCALAPPDATA%\Einherjar\logs`: nessuno di questi file viene toccato dall'aggiornamento. I campi nuovi mancanti in `config.json` prendono il default (serde `default`).
- **Offline / rate limit GitHub**: il popup mostra l'errore (`Non riuscito: ...`) e resta il pulsante «Controlla aggiornamenti»; nessun blocco all'avvio.

## config.json

Percorso: `%APPDATA%\Einherjar\config.json` (creato al primo avvio; i campi mancanti prendono il default). Esempio completo:

```json
{
  "lang": "it",
  "flags": {
    "keep_overlay": true,
    "keep_hermes": false,
    "keep_edge": false,
    "kill_steam": false,
    "keep_streaming": false
  },
  "extra_kill": ["obs64", "spotify"],
  "extra_keep": ["notepad"],
  "extra_bench": ["lightroom"],
  "extra_keep_svc": ["Spooler"],
  "chips": [
    { "name": "obs64", "action": "kill" },
    { "name": "notepad", "action": "keep" }
  ],
  "onboarded": true
}
```

| Campo | Tipo | Default | Cosa fa |
|---|---|---|---|
| `lang` | `"it"` \| `"en"` | `"it"` | lingua dell'interfaccia |
| `flags.keep_overlay` | bool | `true` | tieni aperto NVIDIA Overlay (ShadowPlay) |
| `flags.keep_hermes` | bool | `false` | tieni aperto Hermes gateway + desktop |
| `flags.keep_edge` | bool | `false` | tieni aperto Edge |
| `flags.kill_steam` | bool | `false` | chiudi anche Steam (invertito: `true` = chiudi) |
| `flags.keep_streaming` | bool | `false` | tieni aperto Apollo/Sunshine |
| `extra_kill` | string[] | `[]` | nomi di processo da chiudere sempre (classe `chiudi`) |
| `extra_keep` | string[] | `[]` | nomi da non toccare **mai** (ha la precedenza su `extra_kill` e sulla lista nera) |
| `extra_bench` | string[] | `[]` | nomi marcati **Bench**: chiusi **solo** da Bench 'em All, ignorati da Kill 'em All; riavviati dal Ripristino |
| `extra_keep_svc` | string[] | `[]` | servizi Windows da **non** fermare (restano attivi in Kill 'em All) |
| `chips` | `{name, action}[]` | `[]` | interruttori in evidenza in Easy: `Tieni aperto` se il nome è in `extra_keep`, `Chiudi` se è in `extra_kill` (`action` rispecchia lo stato) |
| `onboarded` | bool | `false` | `false` → l'onboarding ricompare al prossimo avvio |

Regole per i nomi: minuscolo, **senza `.exe`** (es. `obs64`, `spotify`, `nvidia overlay`, `msedge`). Vale il confronto esatto sul nome del processo. La lista nera di sistema (`DENY_NAMES`) e la protezione dei servizi critici non sono modificabili dal config: non si rischiano RPC, DCOM, registro eventi, audio, ecc.

## state.json e log

- `%APPDATA%\Einherjar\state.json` — ripristino in sospeso: `active`, `since`, `updated`, `services[]`, `apps[{name, path, cmd}]`, `docker`, `wsl`, `hermes{killed, desktop_path, gateway}`, `bench`. Serve perché due run di fila o un run interrotto non facciano perdere i servizi fermi del primo.
- `%LOCALAPPDATA%\Einherjar\logs\`
  - `run-*.jsonl` (anche `dryrun-*.jsonl`) — un JSON per riga: `header`, `stream-guard`, `docker`, `wsl`, `hermes`, `kill`, `kill-fail` (con `reason`), `kill-gone` (già chiuso, non un errore), `target-changed`, `skip-deny`, `skip-self`, `skip-bench`, `skip-excluded`, `skip-guard`, `svc`, `svc-result` (con `outcome`), `svc-fail` (con `reason`), `svc-keep`, `summary`;
  - `restore-*.jsonl` — esito del ripristino (servizi, app, errori);
  - `selftest.json` — ultimo `--selftest` (admin, processi, RAM, `flags_present`, versione).

## Sicurezza

- Einherjar **non tocca mai sé stesso**: né i propri antenati né i WebView2 della propria finestra (`skip-self` nel log).
- Deny-list e regex di protezione servizi sono compilate nel programma: i servizi critici (RPC, DCOM, event log, WMI, audio, plug and play…) non si fermano.
- `spacedesk` (servizio + tray) è protetto: serve per lo schermo delle metriche.
- Il Ripristino lancia le app con il **token utente** (via `explorer.exe`), così non ereditano l'amministratore.
- Niente viene installato, niente registro: solo exe, `config.json`, `state.json` e log.

## Problemi comuni

| Sintomo | Causa / rimedio |
|---|---|
| I servizi non vengono fermati (`svc-fail` nel log) | manca l'amministratore: «Riavvia come amministratore» |
| Il riepilogo diceva «Falliti 12» ma erano app già chiuse da sole | dalla 1.0.3 sono contate in «Già chiusi» (`kill-gone`), non tra i falliti |
| `fdPHost`, `RmSvc` restano fermi/lì | hanno dipendenze attive: succede anche con lo script PowerShell, innocuo |
| Restano ~230 processi invece di 100 | ~150 sono di sistema (sessione 0) e non si toccano; Hermes tenuto (`keep_hermes`) aggiunge ~45 processi |
| Il Ripristino non riapre un'app | controlla `restore-*.jsonl`: app avviate con comando vuoto o in `NO_RESTART` non si riaprono |
| Hermes non riparte dopo il ripristino | riavvialo dalla sua scorciatoia (il gateway parte a logon) |
| Non vedo l'overlay NVIDIA | «Tieni NVIDIA Overlay» deve essere on |
| Vuoi provare senza rischi | spunta **Dry run** e guarda il log del riepilogo |

## Versioni

SemVer (`vX.Y.Z`): storia in [CHANGELOG.md](CHANGELOG.md), licenza MIT in [LICENSE](LICENSE).
