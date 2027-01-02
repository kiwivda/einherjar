# Changelog

## Note per chi aggiorna

- **Da versioni ≤ 0.10.1**: l'updater di quelle versioni non verifica la firma: scarica una volta a mano `einherjar.exe`
  (e `einherjar.exe.minisig`) dalla release 1.0.x su GitHub Releases e sostituisci l'exe. L'aggiornamento automatico
  firmato (minisign) vale dalla 0.11.0 in poi.

Formato: [SemVer](https://semver.org/lang/it/) — tag git `vX.Y.Z`.

## [1.1.0] — 2027-01-02

- **«Cosa fa»**: nuova colonna in entrambe le tabelle di Advanced (Programmi e Servizi) con la spiegazione in chiaro
  della voce. `desc.rs`: dizionario IT/EN integrato (programmi delle liste, strumenti di misura, processi di sistema,
  servizi di Windows) con prefissi per i nomi per utente (`cbdhsvc_105d64` → appunti); fallback per i programmi sulla
  descrizione dell'exe dalle risorse di versione (`sys::file_description` via `GetFileVersionInfo*`), per i servizi sul
  nome visualizzato di Windows. Nel pannello «?» riga «Cosa fa»; tooltip nella tabella e nell'anteprima; la ricerca
  guarda anche la descrizione; colonne Percorso/Cosa fa ridimensionate (max 230/320 px) così le 7 colonne entrano nella
  finestra senza scorrimento. IT/EN. Copertura misurata su questo PC: 91/91 programmi, 87/87 servizi.
- Test: 26 unitari (+ `descrizioni_in_chiaro`).

## [1.0.3] — 2027-01-02

- **«Già chiusi» non è più un fallimento**: `terminate_verified` che risponde `NotFound` (processo sparito tra la lettura e
  l'azione: Edge che si chiude da solo, Docker Desktop dopo `--quit`) ora produce `kill-gone` e il contatore `Summary.gone`,
  invece di `kill-fail`/`failed`. Nella corsa reale del 02/01 erano 12 su 111 chiusure (10 msedge, docker desktop, docker):
  il riepilogo mostrava «Falliti 12» e il pulsante Riprova a sproposito. Ora: Falliti 0 · Già chiusi 12.
- `kill_effect()` (enum `KillEffect`) mappa gli esiti in un punto solo; test `esito_kill_not_found_non_e_fallimento` (25 test).
- CLI: riga riepilogo con «già chiusi: N»; UI: contatore «Già chiusi» (IT/EN).

## [1.0.2] — 2027-01-01

- Finestra principale: dimensione di apertura predefinita **1299×1119** — Tauri 2 applica `width`/`height` di
  `tauri.conf.json` in pixel **fisici** (verificato: con 1039×895 la finestra usciva a 831×716 logici a DPI 125%).
  1299×1119 px fisici = client 1039×895 logici a DPI 125% = la misura della finestra dell'utente. Prima 1000×720.

## [1.0.1] — 2027-01-01

- (superata dalla 1.0.2) Tentativo: width/height passati a 1039×895, ma Tauri li interpreta come pixel fisici →
  finestra troppo piccola a DPI 125%.

## [1.0.0] — 2027-01-01

Prima 1.0: Streaming Guard, report RAM/VRAM, confronto fra corse Bench. (Per scelta: nessun profilo oltre Gaming/Bench e
nessun avvio automatico per gioco.)
- **Streaming Guard** (`Config.stream_guard`, default `true`, casella in Advanced): `engine::stream_status()` rileva il
  host di streaming (apollo/sunshine/encoderserver) e le connessioni TCP attive sulle porte 47984–48010 / del processo
  host (`sys::netstat_tcp`). Con un client collegato il host e il servizio di streaming non vengono chiusi (log
  `skip-guard`, `svc-keep` con `reason: stream-guard`), l'anteprima lo segnala (`Preview.guard_active`) e il riepilogo
  mostra «Streaming Guard attivo».
- **Report VRAM**: `sys::gpu_mem()` legge `nvidia-smi` (in System32, senza finestra) → `Summary.vram_total_mb`,
  `vram_free_before_mb`, `vram_free_after_mb`; il riepilogo UI e la CLI mostrano «VRAM libera: prima → dopo / totale».
- **Confronto benchmark**: ogni corsa Bench (non dry-run) viene registrata in `%APPDATA%\Einherjar\bench-runs.json`
  (`BenchRun`, ultime 30); `Summary.bench_prev` porta la corsa precedente e il riepilogo Bench mostra il confronto con
  delta di RAM libera dopo, VRAM libera dopo, processi chiusi e tempo (prima corsa = riferimento). CLI `history`.
- Test: 23 unitari (+ streaming guard, trim cronologia bench).

## [0.13.0] — 2027-01-01

UX: anteprima/conferma con esclusioni per corsa, stato sessione, «Perché questa voce?», riepilogo con contatori e
Riprova, codici motore tradotti, accessibilità.
- **Anteprima e conferma** (`plan_preview` → `engine::preview`): prima di eseguire, elenco di programmi, servizi e azioni
  (Docker/WSL/Hermes) con caselle; togliere la spunta esclude la voce **solo per quella corsa** (`exclude` in `run()` e
  CLI `--exclude a,b`); log `skip-excluded`/`svc-excluded`, contatore `Summary.excluded`. Con Dry run si parte subito.
- **Stato sessione** in alto: Pronto / Gaming attivo / Bench attivo / Ripristino parziale (`State.partial`).
- **«Perché questa voce?»**: `classify_one()` restituisce anche il motivo (`ClassRow.reason`: bench-user, bench-list,
  keep-user, kill-user, deny-list, kill-list, cond-flag, no-restart, known, new); il pulsante `?` in Advanced apre un
  pannello con classe, motivo e decisione immediata (condizionali compresi).
- **Riepilogo**: `Summary.changed/failed/excluded/svc_failed`, riga contatori e pulsante **Riprova**; il ripristino
  parziale mostra «PARZIALE» e note strutturate (`RestoreOutcome.services_warn/skipped: Vec<NoteItem>{name, code}`)
  tradotte in UI e stampate come `nome (codice)` in CLI.
- **Accessibilità**: font minimo 12 px in tutta la UI, `Esc` chiude le modali (l'onboarding al primo avvio no),
  focus gestito su apertura/chiusura, `role="dialog"`/`aria-modal`, `aria-live` su progresso e stato, `scope="col"`
  sulle intestazioni, outline da tastiera, statistiche aggiornate solo con finestra visibile.
- **Screenshot README** rifatti a 1250×937 (easy, advanced, services) + nuovi `preview.webp` e `why.webp`.
- Test: 21 unitari (invariati) + verifica harness: anteprima 37 voci, esclusione di 3 voci inviata come `exclude`,
  riepilogo con falliti 2 / esclusi 3, Riprova, why-modale, Esc, toggle EN.

## [0.12.0] — 2027-01-01

Identita' del processo, stop servizi verificato, CLI completa, log puliti.
- **Niente piu' PID "cieco" (TOCTOU)**: `ProcInfo.created` (creation time FILETIME via `GetProcessTimes`,
  `sys::process_create_time`); `terminate_verified()` apre **un solo handle** con
  `PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION`, verifica creation time + immagine
  (`QueryFullProcessImageNameW`) e termina; se il PID e' stato riusato restituisce `TargetChanged` e nel log compare
  `target-changed` (con `expectedCreated`/`expectedExe`) distinto da `kill-fail` (che ora porta `reason`:
  `access-denied|not-found|failed`). Anche la chiusura gentile (`WM_CLOSE`) verifica l'identita' prima di postare
  (`close_main_window_verified`); processo gia' terminato → `not-found`, non errore generico.
- **Servizi via SCM con esito strutturato**: `sys::service_stop_ex(name, timeout_ms)` → `StopOutcome`
  (`stopped|already-stopped|svc-not-found|access-denied|cannot-stop|stop-timeout|dependent-running|failed`);
  controlla lo stato iniziale, l'esito di `ControlService` (1051/1061/1062/1063/5), i dipendenti attivi
  (`EnumDependentServicesW`) e attende `STOP_PENDING → STOPPED` con timeout 4 s. Log `svc-result` per ogni servizio e
  `svc-fail` con `reason`. `svc <nome> stop` stampa l'esito.
- **CLI**: `ps [--json] [--session N] [--name PAT] [--sort name|pid|mem|session]` (con `created` nel JSON), `--help`,
  argomenti validati con uscita 2, `svc <nome> stop` strutturato; codici di uscita 0/1/2/3/5 documentati nell'help.
- **Log**: la command line completa non si scrive di default (solo nome/percorso/PID/`created`); opzione
  `log_cmd` in Advanced per includerla, sempre passata da `redact_cmd()` (password/token/secret/API key, `KEY=VAL`,
  credenziali negli URL, `Bearer`/`Basic`). Rotazione automatica in `%LOCALAPPDATA%\Einherjar\logs`: elimina i
  `.jsonl` piu' vecchi di 30 giorni e, oltre 10 MB totali, i piu' vecchi fino a rientrare.
- **Test**: 21 test unitari (identita' processo con processo reale, stop servizio inesistente, percorsi di sistema,
  redazione segreti, rotazione log per eta' e dimensione).

## [0.11.0] — 2027-01-01

Stato transazionale, aggiornamenti firmati, lock fra GUI e CLI, configurazione validata.
- **Firma minisign obbligatoria**: `update::verify_signature` (crate `minisign-verify`, Ed25519 prehash) con la chiave
  pubblica incorporata (`MINISIGN_PUBKEY`). L'update scarica `einherjar.exe` **e** `einherjar.exe.minisig`, rifiuta
  release senza firma o con firma non valida, ri-verifica il file su disco prima di installarlo. Chiave privata fuori
  dal repo (`%USERPROFILE%\.minisign\einherjar.key`). Nuovo comando `einherjar.exe verify <file> [-x firma]`.
- **Rollback dell'aggiornamento**: lo script PowerShell salva `.old`, avvia il nuovo exe e, se esce subito (entro 8 s),
  rimette `.old` al suo posto e riavvia il vecchio.
- **`state.json` atomico e salvato dopo ogni azione**: `write_atomic` (copia `.bak`, tmp nella stessa cartella, rename);
  checkpoint del motore dopo ogni chiusura/app, Docker, WSL, Hermes, servizio fermato, fine fase.
- **Ripristino parziale**: se un servizio resta fermo o un'app non parte, lo stato resta attivo con **solo** le voci
  mancanti (`RestoreOutcome.partial`, `.remaining`); nuovo tentativo idempotente (uscita CLI 5 = parziale).
  `AppEntry` validati prima del riavvio: percorso assoluto, `.exe`, esistente, fuori da Temp, Windows, Hermes; le voci
  scartate finiscono in `skipped` con il motivo.
- **Lock globale**: `%LOCALAPPDATA%\Einherjar\run.lock` (pid + data) fra GUI e CLI per run e ripristino; se un altro
  processo è vivo → `operazione gia' in corso (PID n)` (uscita CLI 3), lock orfano rimosso e riacquisito.
- **Config validata e con errori**: `try_load_config`/`save_config`/`save_state` restituiscono `Result`; i comandi Tauri
  `get_config`/`set_config`/`run_mode`/`restore_now` propagano l'errore (niente `unwrap_or_default`). `config.json`
  illeggibile → copia in `config.json.bak` + avviso in UI; limiti: 200 nomi per lista, 80 caratteri, caratteri ammessi,
  chip max 40 con azione solo `kill|keep`, servizi lowercase, `lang` solo `it|en`.
- **Denylist a tre livelli** (corregge la 0.10.1): `NEVER_KILL` (sistema) e `HARD_DENY` (shell, sicurezza, Einherjar)
  non sono scavalcabili da nulla; `extra_keep` vince sempre; in Bench i `BENCH_TARGETS`/`extra_bench` si chiudono anche
  se in `DENY_NAMES`; `extra_kill` esplicito può chiudere le utility di monitoraggio (RTSS, Afterburner, HWiNFO…),
  cosa che la 0.10.1 aveva bloccato per errore.
- **Test**: 16 test unitari (`cargo test --release`) — inclusi vettore minisign valido/manomesso, lock, write_atomic,
  limiti config, voci di stato non valide, semantica della denylist.

## [0.10.1] — 2027-01-01

Hardening dopo la revisione di sicurezza di v0.10.0.
- **Denylist inviolabile**: `is_denied()` controlla prima di tutto `NEVER_KILL` (system, registry, smss, csrss, wininit,
  winlogon, services, lsass, lsaiso, lsm, dwm, svchost, fontdrvhost, sihost, einherjar) e `DENY_NAMES`: `extra_kill` non
  puo' piu' scavalcarle. `extra_keep` vince sempre, anche su Bench. `sanitize_config()` ripulisce la config (nomi
  normalizzati, niente doppioni, niente protetti in `extra_kill`/`extra_bench`, chip coerenti) e viene applicata in
  `load_config`/`set_config`.
- **`open_url`**: niente piu' `cmd /C start`; validazione stretta (solo `https://github.com/kiwivda/einherjar…`,
  niente credenziali/porte/backslash/`..`/query, frammenti sicuri) e apertura con `ShellExecuteW`.
- **Percorsi assoluti**: `wsl.exe`, `wscript.exe`, `curl.exe`, `powershell.exe` lanciati da System32 (via
  `GetSystemDirectoryW`); Docker Desktop solo da `%ProgramFiles%\Docker\Docker\Docker Desktop.exe` (mai dallo snapshot).
- **Ripristino app senza `.cmd` nel temp**: con privilegi elevati si usa il token di explorer.exe
  (`CreateProcessWithTokenW`), fallback a explorer/.cmd in `%LOCALAPPDATA%\Einherjar\run`; i servizi da riavviare
  devono appartenere alle liste; lo script gateway parte via `wscript.exe` assoluto.
- **Update**: la cache in `%LOCALAPPDATA%\Einherjar\updates` non viene piu' riusata (si riscarica sempre), URL di
  download ammessi solo da github.com/githubusercontent, override `EINHERJAR_TEST_CURRENT` solo in build di debug.
- **CSP Tauri** attiva (`default-src 'self'`, niente eval, ipc consentito) e `escHtml` su ogni valore dinamico in UI.
- **Pulizia regole**: `PROTECT_SERVICE` ora confronta nomi esatti o pattern con `*` (via il `contains`): il preset
  `SensorService/SensorDataService/SensrSvc` e `TermService…` tornano efficaci; `msedgewebview2` non e' piu' chiuso
  (lo usano Teams/Telegram/widget) e in Advanced risulta "tieni aperto"; la fase Hermes gira solo se Hermes c'e' e
  chiude solo il suo albero (niente piu' `uv`/`uvx`/`mcp-for-blender` generici).
- **Nuove Azioni rapide**: «Chiudi Docker Desktop» (`kill_docker`) e «Spegni WSL» (`kill_wsl`), default accesi come
  prima; chip in Easy e caselle in Advanced.
- **CLI**: i flag partono da `cfg.flags` (non piu' `Flags::default()`), argomenti sconosciuti rifiutati con uscita 2
  (un `--dryrun` non esegue piu' nulla), nuovi `--keep-docker/--kill-docker/--keep-wsl/--kill-wsl`.
- **CI**: step `cargo test --release` prima della build, `permissions: contents: read`.
- **Test unitari** (`cargo test`): denylist, keep>bench, sanitize, URL ammessi/rifiutati, servizi protetti.

## [0.10.0] — 2027-01-01

- **Risolto: Apollo/Sunshine non si chiudeva.** I processi `sunshine.exe`/`sunshinesvc.exe` appartengono a SYSTEM:
  sysinfo non ne ricavava la sessione (`u32::MAX`) e venivano scartati dal filtro «sessione 1» (quindi invisibili
  in Advanced e mai chiusi). Ora la mappa delle sessioni arriva da WTS (`WTSEnumerateProcessesExW`) con fallback
  su `ProcessIdToSessionId`; `sunshinesvc` e `apollo` sono nomi condizionali del gruppo streaming; il servizio
  `ApolloService` (e `sunshine`) è trattato in modo condizionale da `is_stream_service`. Verificato: audit →
  `sunshine cond`, dry-run → `kill` di sunshine + `svc` ApolloService.
- **Sessione corrente dinamica** (`sys::current_session()`) invece di 1 cablato.
- **Niente più servizi «falliti» in silenzio senza amministratore**: `phase_services` scrive una sola riga
  `svc-skip` (`reason:no-admin`, `would:N`), il motore registra `{"t":"admin"}` e `{"t":"no-admin"}`, e
  `Summary.admin` fa comparire l'avviso nel riquadro risultato.
- **`kill-fail`**: se `TerminateProcess` fallisce (tipico dei processi SYSTEM senza elevazione) il processo non
  viene più contato come chiuso; il log lo segna.
- Nuova CLI di diagnostica `ps [testo]`; help e manuale aggiornati.

## [0.9.1] — 2027-01-01

- **Colonne allineate fra Programmi e Servizi**: la tabella Servizi ora segue lo stesso ordine
  della tabella Programmi — Servizio · Stato · **PID** · RAM (MB) · Descrizione · Regola (Prima: Servizio ·
  Descrizione · Stato · RAM (MB) · Regola). Il PID è il processo che ospita il servizio («—» se fermo),
  ordinabile come le altre colonne.

## [0.9.0] — 2027-01-01

- **Colonna RAM (MB) anche nella linguetta Servizi**: `SvcInfo` ora legge il PID del servizio da
  `SERVICE_STATUS_PROCESS` e `engine::service_rows` lo incrocia con la snapshot dei processi
  (`SvcRow.pid/mb/shared`); valore arrotondato, «—» per i servizi fermi, ordinabile come le altre.
  Con `svc table` (CLI) si stampa il JSON della tabella servizi. Sul PC: 84 servizi in elenco, 49 accesi.
- HELP in-app, `MANUAL.md` e screenshot `advanced_services.webp` aggiornati.

## [0.8.0] — 2027-01-01

- **Filtri e ordinamento** in entrambe le linguette di Advanced.
  Programmi: menu «Tutte le classi» (Chiudi, Tieni aperto, Condizionale, Chiudi per Bench, Gestito, Nuovo);
  Servizi: menu «Tutti i servizi» (in esecuzione, Da fermare, tenuti attivi, fermo, Solo Bench).
  Intestazioni cliccabili per ordinare (secondo clic inverte, freccia dorata sulla colonna attiva).
- **Colonna «MB» rinominata «RAM (MB)»** con suggerimento «Memoria RAM totale usata da questo programma»:
  è la somma della memoria di tutti i processi con quel nome.
- **Layout con più respiro** in Advanced: 14–16 px fra i blocchi (Azioni rapide, barra strumenti, tabella),
  padding di pannelli, celle e intestazioni aumentato.
- Help in-app, `MANUAL.md`, `README` e screenshot aggiornati.

## [0.7.0] — 2027-01-01

- **Advanced a due linguette: Programmi · Servizi**. La tabella dei servizi di Windows sostituisce il
  pannello a chip: colonne Servizio · Descrizione · Stato (in esecuzione / fermo) · Regola
  (`Ferma` predefinito, `Tieni attivo` → `extra_keep_svc`, cerchio `↺`), ricerca, badge Bench per i
  servizi solo-Bench, contatore «servizi da fermare: N · K tenuti attivi». Nuovo comando Tauri
  `service_table` (`engine::service_rows`).
- **Preset sicuro esteso** (`src-tauri/src/preset.rs`, non tocca `rules.rs`):
  `SAFE_APPS` — Teams, Skype, Slack, Zoom, Cortana/SearchApp, YourPhone, PeopleExperienceHost,
  aggiornatori Adobe/Acrobat/iTunes/Java, Office Click-to-Run, Dropbox/Google Drive, giochi
  preinstallati e app Xbox di contorno; `SAFE_SERVICES` — SysMain, Fax, WalletService, RemoteRegistry,
  TermService/SessionEnv/UmRdpService, TabletInputService, wisvc, SCPolicySvc, ScDeviceEnum, WPCSvc,
  sensori, workfolderssvc, MSiSCSI, seclogon, WpnService, WpnUserSvc*, BcastDVRUserService*.
  Sul PC di Andrea i servizi fermati passano da 47 a 49.
- Help in-app, `MANUAL.md`, `README` (nuovo screenshot della linguetta Servizi) aggiornati.

## [0.6.0] — 2027-01-01

- **Preset già attivo al primo avvio**: le liste integrate marcano già i programmi
  (`Chiudi`) e i servizi; l'onboarding ora lo dice esplicitamente («{n} programmi e {m} servizi già
  marcati nelle liste integrate: non devi fare nulla») così nessuno deve spulciare l'elenco.
- **Pannello Servizi di Windows in Advanced**: elenco dei servizi accesi che Kill 'em All fermerebbe,
  ciascuno come chip — rosso = verrà fermato, grigio = tenuto attivo. Clic per tenerlo attivo
  (`extra_keep_svc` nel config, log `svc-keep` nel motore); il contatore «servizi da fermare» li sottrae.
- Help in-app, `MANUAL.md`, `README` aggiornati (nuovo campo `extra_keep_svc`).

## [0.5.0] — 2027-01-01

- **Immagini di sfondo nei tre pulsanti**: le icone folklore non stanno più come riquadri ma come
  **sfondo dei box** (`.card-art`): doppio strato sovrapposto — uno in bianco e nero e uno a colori —
  con `mask-image` che va da trasparente a sinistra a visibile a destra; la versione a colori entra
  solo nella metà destra, così la sfumatura passa da grigio a colori. Velatura scura sfumata per
  mantenere leggibile titolo e sottotitolo; al passaggio del mouse la parte a colori si accende.
- **Nuova immagine per Ripristino**: `ui/restore.webp` (gli einherjar risorgono all'alba davanti a
  Valhalla, corvi in volo), generata in locale come le altre due (seed 8122).
- README aggiornato e screenshot Easy rigenerato.

## [0.4.0] — 2027-01-01

- **Bench 'em All** (era «Bench»): chiude quello che è marcato **Bench** — gli strumenti di misura
  integrati più i programmi che scegli tu in Advanced. Nuovo campo `extra_bench` in `config.json`
  (serde default → i config esistenti restano validi); un nome in `extra_bench` **non** viene toccato
  da Kill 'em All (log `skip-bench`), solo la fase Bench lo chiude (`mode: bench`) e il Ripristino lo riapre.
  Classe `chiudi per bench` anche per i nomi marcati; badge e suggerimenti aggiornati.
- **Colonna Regola**: terzo comando **Bench** accanto a Chiudi / Tieni aperto / ↺ reset. Il reset
  toglie tutte le regole (extra_kill, extra_keep, extra_bench).
- **Onboarding**: la scelta per ogni programma è ora Chiudi / Tieni aperto / **Chiudi per Bench**.
- **Icone folklore nei pulsanti**: `ui/kill.webp` (einherjar caduto con il corvo) su Kill 'em All e
  `ui/bench.webp` (bilancia runica e clessidra colpite dal fulmine) su Bench 'em All; generate in locale.
- **Scansione dei processi**: all'avvio l'app classifica subito i processi e, se ce ne sono di
  sconosciuti (`nuovo`), compare un pallino sul tab Advanced e in basso «N nuovi programmi sconosciuti —
  vedi Advanced». La scansione si rifà a ogni apertura di Advanced e col pulsante Aggiorna.
- Sottotitolo del pulsante Bench aggiornato («Chiude i programmi marcati Bench»), help in-app,
  `MANUAL.md`, `README` e screenshot.

## [0.3.0] — 2027-01-01

- **Aggiornamenti**: all'avvio (e ogni 10 minuti quando apri il popup) Einherjar interroga le
  release GitHub (`api.github.com/repos/kiwivda/einherjar/releases/latest` via `curl.exe`).
  Se c'è una versione più nuova il **numero di versione** in basso a destra prende un
  **pallino dorato** pulsante; cliccandolo si apre il popup **Aggiornamenti** con versione
  attuale, ultima release, note e i pulsanti «Aggiorna e riavvia», «Controlla aggiornamenti»,
  «Apri su GitHub», «Chiudi».
- **Aggiorna e riavvia**: scarica `einherjar.exe` dalla release in
  `%LOCALAPPDATA%\Einherjar\updates\` (verifica PE, niente doppi download), poi uno script
  PowerShell nascosto aspetta l'uscita, mette l'exe corrente in `einherjar.exe.old`, copia il
  nuovo e riavvia. L'app esce da sola. Se la cartella dell'exe non è scrivibile lo dice e
  rimanda alla pagina GitHub.
- **Impostazioni conservate**: `config.json`, `state.json` e i log stanno in `%APPDATA%\Einherjar`
  / `%LOCALAPPDATA%\Einherjar\logs`, fuori dall'exe: l'aggiornamento non li tocca.
- **CLI**: `einherjar.exe check-update` (JSON), `upd-download`, `upd-apply`.
- Manuale in-app (nuova sezione Aggiornamenti), `MANUAL.md`, `README` e screenshot del popup.

## [0.2.12] — 2027-01-01

- **Advanced — classe condizionale**: al posto della parola «Condizionale» il badge mostra lo stato
  reale deciso in Azioni rapide (`Tieni aperto` / `Chiudi`), con suggerimento.
- **«Interruttori» → «Azioni rapide»** (pannello in Advanced; IT/EN `Quick actions`).
- **Caselle di spunta Mjolnir**: il martello è alto a riposo e si abbassa con bagliore quando è attivo
  (vale per Azioni rapide, Dry run e onboarding). Restano checkbox veri, accessibili da tastiera.
- **Colonna Regola**: tre comandi per riga — `Chiudi`, `Tieni aperto` e il cerchio `↺` (reset) a destra;
  la regola attiva è in oro, il cerchio si accende quando c'è una regola da togliere.
- **Suggerimenti** (title) su tutti i controlli cliccabili — pulsanti, chip, caselle, tab, righe —
  con testi in una riga (≤ 10 parole), IT/EN.
- Manuale in-app, `MANUAL.md`, `README` e screenshot aggiornati.

## [0.2.11] — 2027-01-01

- **Storia — nuovo banner**: `ui/lore/hero.webp` (1792×768, generato in locale) dedicato al titolo:
  Valhalla sulla sinistra, l'esercito degli einherjar nella piana, l'albero Yggdrasil con Odino a destra.
  Prima il banner riusava la tavola «I prescelti» (prima e seconda immagine identiche).
- Hero a tutta larghezza con titolo e sottotitolo **sovraimpressi e centrati** (velo radiale scuro per
  la leggibilità); la tavola «I prescelti» resta solo nella sua pagina con il testo a lato.
- README: aggiunto il banner nella gallery della Storia; screenshot aggiornato.

## [0.2.10] — 2027-01-01

- **Storia**: immagini ingrandite (hero a metà schermo, tavole al 48% della riga) e testo sempre
  **a lato** dell'immagine (titolo + capoverso in colonna; prima il capoverso finiva sotto).
- **Advanced — classi rinominate e spiegate**: badge e contatori ora dicono `Chiudi`,
  `Condizionale`, `Tieni aperto`, `Gestito`, `Chiudi per Bench`, `Nuovo`; passando il mouse su
  un badge compare il suggerimento. Anche le etichette dei 5 checkbox sono allineate
  (`Tieni aperto …` / `Chiudi Steam`).
- Manuale in-app e `MANUAL.md`: tabella completa delle classi con la differenza
  **Gestito ≠ Condizionale**; README e screenshot aggiornati.

## [0.2.9] — 2027-01-01

- **Interruttori con un verbo solo**: acceso = `Tieni aperto X`, spento = `Chiudi X` (prima
  convivevano «Tieni…», «Non chiudere…», «Chiudi anche…»). Vale anche per i 5 interruttori
  di base: Steam è mostrato con la semantica invertita (`kill_steam` false = «Tieni aperto
  Steam», default). I chip utente e le regole extra passano da uno stato all'altro con un
  clic (ON → `extra_keep`, OFF → `extra_kill`) e si rimuovono con ✕.
- Migrazione automatica dei config esistenti: ogni chip finisce in `extra_keep` (ON) o
  `extra_kill` (OFF), coerentemente con l'etichetta mostrata.
- `+ aggiungi` e onboarding: le due opzioni si chiamano ora `Chiudi` / `Tieni aperto`.
- Manuale in-app, `MANUAL.md` e README aggiornati; screenshot del README rigenerati.

## [0.2.8] — 2027-01-01

- Nuova scheda **Manuale** (IT/EN) nell'app: cos'è Einherjar, Easy (pulsanti, interruttori, chip),
  Advanced (classi e regole), CLI, tutti i campi di `config.json`, `state.json` e log, sicurezza e
  problemi comuni.
- `MANUAL.md` nel repo (stessa guida, formato Markdown).
- **Advanced → Ripercorri onboarding**: riapre il modale di onboarding per rivedere/scegliere i
  programmi in evidenza (stesso effetto di `"onboarded": false`).

## [0.2.7] — 2026-12-31

- CLI: `audit` accetta anche l'alias `classify`; nuovo comando `status` (stato in JSON).
- CI: smoke test del workflow usa `audit --json` (prima `classify` non esisteva e cadeva
  nel ramo GUI, lasciando il runner appeso).

## [0.2.6] — 2026-12-31

Prima importazione pubblica su GitHub.

- Onboarding bloccante al primo avvio (`onboarded` in `config.json`): benvenuto + scelta dei
  programmi da mettere in evidenza (lista processi nuovi + nome libero, azione chiudi/tieni),
  con uscita esplicita «Salta: non metto nulla in evidenza».
- Tab **Storia** bilingue (IT/EN) con tre tavole illustrate generate in locale (FLUX.2 Klein):
  i prescelti, la sala dei caduti, alba e Ragnarök.
- Chip degli interruttori pertinenti al PC: `flag_presence` rileva il software installato
  (Edge, Steam, NVIDIA Overlay, Hermes, Apollo/Sunshine); i flag modificati restano visibili.
- Interruttori utente (`chips`): `+ aggiungi` con autocompletamento dei processi, on/off
  persistente, ✕ per rimuovere.
- Versione nel footer a destra (`vX.Y.Z`), tile VERSIONE rimossa dalla riga statistiche.
- Fix: barra a 100% in chiusura, comandi Tauri async (niente finestra bianca), WebView2
  della propria finestra protetti dal motore (`skip-self`), log `restore-*.jsonl`.
- Scrollbar scure con rune dorate; banner «ripristino in sospeso» rimosso (la card
  Ripristino si accende e mostra la data).

## Versioni precedenti (0.1.x – 0.2.5)

Sviluppo locale, non taggato. Porting delle regole da `gaming-mode.ps1` in Rust, engine con
fasi docker/wsl/hermes/app/passata-2/servizi, snapshot e ripristino con `state.json`, CLI
scriptabile, GUI Tauri 2, `--selftest`, classificatore per tabella Advanced.
