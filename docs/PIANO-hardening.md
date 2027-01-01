# Piano di lavoro dopo le revisioni di v0.10.0

Fonti: `G:\Downloads\Einherjar_Analisi_e_Proposte_v0.10.0.md` (A), `Einherjar-V0-10-0-Analisi-E-Proposte.md` (B),
`einherjar-v0.10.0-analisi.md` (C). Verifica sul codice locale v0.10.0 (commit 11d95a3).

## Esito della verifica

| Punto | Fonte | Esito sul codice | Nota |
|---|---|---|---|
| `extra_kill` scavalca `DENY_NAMES` | A S1, B A3, C S5 | **confermato** | `is_denied()`: extra_keep → extra_kill → DENY; in Bench `is_bench_name` ritorna false prima di extra_keep |
| `open_url` con `cmd /C start` e `starts_with` | A S3, C S3 | **confermato** | accetta host tipo `github.com/kiwivda/einherjar.attacker.example` |
| `csp: null` + `withGlobalTauri: true` | A S8, C S3 | **confermato** | |
| `innerHTML` con nomi da config senza escape | C S3 | **confermato** | `renderRows`, `renderChips`, onboarding, datalist |
| update: solo `MZ` > 400KB, cache riusata, `apply-update.ps1` in `%LOCALAPPDATA%` | A S2, C S2 | **confermato** | + `EINHERJAR_TEST_CURRENT` attivo in release |
| Docker eseguibile preso dallo snapshot | C S1 | **confermato** | fallback su `C:\Program Files\...` solo se vuoto |
| `wsl.exe`, `curl.exe`, `powershell.exe`, `cmd`, `wscript` lanciati per nome | C S4 | **confermato** | |
| `state.json` può far avviare servizi arbitrari / AppEntry non validati | C S6, A S9 | **confermato** | `service_start(name)` diretto; rilancio app via `.cmd` temporaneo |
| `restore()` mette `active=false` sempre | A S5, C U1 | **confermato** | le voci fallite si perdono |
| `state.json` salvato solo a fine run | C U2 | **confermato** | `save_state` solo a fine `run()` |
| `cli_flags` parte da `Flags::default()`, argomenti sconosciuti ignorati (`--dryrun` esegue) | C U4 | **confermato** | |
| `PROTECT_SERVICE` con `"sens"` a sottostringa | C U6 | **confermato** | blocca `SensorService`, `SensorDataService`, `SensrSvc`: le voci del preset 0.7 non hanno effetto |
| polling `system_state` ogni 5 s con snapshot completo | C U5 | **confermato** | `setInterval(refreshStats, 5000)` |
| chiusura confezione: `msedgewebview2` in lista kill, `uv`/`uvx`/`mcp-for-blender` sempre, Docker/WSL senza interruttore | C U3 | **confermato** | |
| log con command line completa | A S11, C S7 | **confermato** | `log_kill` scrive `cmd` |
| PID cieco (TOCTOU / riuso PID) | A S4, B A2 | **confermato** | `terminate(pid)` riapre per PID |
| concorrenza GUI/CLI | A S6 | **confermato** | nessun lock |
| `service_plan` ignora `extra_keep_svc` | C U6 | **obsoleto** | la UI usa `service_table`; `service_plan` resta solo per compatibilità |
| card Bench «chiude solo i marcati» | C U6 | **obsoleto** | testo aggiornato in v0.4.0 |
| screenshot README fermi alla v0.5.0 | C U8 | **falso** | rigenerati fino a v0.9.1 |
| helper elevato separato con named pipe | B A5 | **architettura diversa** | rimandato, vedi decisioni |

## Fasi proposte

### v0.10.1 — Patch di sicurezza (P0)
1. `NEVER_KILL` prima di tutto (anche Bench e `extra_kill`, anche da config): `system, registry, smss, csrss, wininit,
   winlogon, services, lsass, lsaiso, lsm, dwm, svchost, einherjar` + albero proprio. Test unitari con config ostile.
2. `open_url`: comandi fissi `open_repo`/`open_release`/`open_docs` con URL costanti + `ShellExecuteW` (niente `cmd`).
3. `update`: rifiuto riuso cache, verifica hash/firma (minisign con chiave pubblica incorporata) prima di copiare,
   `EINHERJAR_TEST_CURRENT` solo `#[cfg(debug_assertions)]`, script di swap scritto in directory non scrivibile
   dall'utente o sostituito da rename `.old` + `spawn`.
4. `phase_docker`: eseguibile solo da `%ProgramFiles%\Docker\Docker\Docker Desktop.exe` (o KnownFolder), mai da snapshot.
5. Percorsi assoluti per `wsl.exe`, `curl.exe`, `powershell.exe`, `cmd.exe`, `wscript.exe` via
   `GetSystemDirectoryW`/`GetWindowsDirectoryW`.
6. `escHtml` su ogni valore dinamico in `app.js` + CSP Tauri (`default-src 'self'`).
7. `PROTECT_SERVICE`: confronto per nome esatto (non `contains`), togliere `"sens"` → il preset Sensor* funziona;
   escludere `msedgewebview2` dalla lista kill (condiviso fra app).
8. `extra_keep` vince sempre su Bench (`is_denied`).
9. Fase Hermes solo se Hermes è rilevato (albero di processo).

### v0.11.0 — Stato transazionale, update robusto, config — **FATTO** (firma minisign, rollback, stato atomico + checkpoint, ripristino parziale, lock GUI/CLI, config validata con Result, denylist a 3 livelli)
1. `state.json`: salvataggio atomico (tmp + rename + `.bak`) e **dopo ogni azione**; restore parziale
   (`active` resta se ci sono voci fallite, `retry` idempotente, `AppEntry` validati: path assoluto, esistente, no temp).
2. Update firmato end-to-end + rollback `.old` se il nuovo exe non parte.
3. Lock globale (file lock in `%LOCALAPPDATA%`) fra GUI e CLI; rifiuto `operation-in-progress`.
4. `validate_config()` in `set_config` e `load_config`: normalizzazione nomi, limiti lunghezza/conteggio,
   enum `Kill|Keep|Bench`, conflitti, rifiuto deny; config corrotta → `.bak` + errore visibile.
5. `load_config`/`save_config`/`save_state` con errori restituiti (no `unwrap_or_default` nei comandi Tauri).

### v0.12.0 — Identità, SCM, CLI, log — **FATTO** (identità processo + target-changed, StopOutcome SCM con timeout/dipendenti, ps completo + --help + exit code, log senza cmd di default + redazione + rotazione)
1. Identità target: `OpenProcess` unico + `GetProcessTimes` (creation time) + `QueryFullProcessImageNameW`;
   log `target-changed` distinto da `kill-fail`.
2. Servizi via SCM: verifica `ControlService`, `STOP_PENDING` con timeout, dipendenti, esiti
   `svc-not-found|access-denied|stop-timeout|dependent-running|already-stopped`.
3. CLI: `cli_flags` parte da `cfg.flags`; rifiuto argomenti sconosciuti; exit code 0/1/2/3/5; `ps --json`,
   `--session`, `--name`, `--sort`; `--help`.
4. Log: redazione argomenti sensibili, niente `cmd` di default, rotazione 30 giorni/limite dimensione.

### v0.13.0 — UX — **FATTO** (anteprima con esclusioni per corsa, stato sessione, perché questa voce, riepilogo contatori + Riprova, codici motore i18n, accessibilità, polling su visibilità, screenshot)
Anteprima/conferma (elenco escludibile per la singola corsa), stato sessione persistente (Pronto / Gaming / Bench /
Ripristino parziale), «Perché questa voce?», riepilogo con successi/saltati/falliti + retry, codici motore → i18n,
accessibilità (≥12 px, Esc, focus, ARIA), polling solo a finestra visibile, screenshot README.

### v1.0.0 — Feature — **FATTO** (solo Streaming Guard, report RAM/VRAM e confronto benchmark: per decisione dell'utente niente profili oltre Gaming/Bench e niente avvio automatico per gioco)
Profili (Gaming/Bench/Streaming/Inferenza/Lavoro), avvio automatico per gioco + ripristino all'uscita,
Streaming Guard, report RAM/VRAM prima-dopo, confronto benchmark before/after.

## Decisioni — chiuse (nessuna in sospeso)

Tutte risolte durante l'hardening 0.10.1 → 1.0.2; nessuna voce aperta.

| # | Decisione | Esito | Dove |
|---|---|---|---|
| 1 | Firma delle release: minisign o Authenticode | **minisign** (gratis, chiave locale). L'updater verifica Ed25519 con la chiave pubblica incorporata (`MINISIGN_PUBKEY`), rifiuta senza `.minisig` valido, ricontrolla su disco prima di applicare; CLI `verify <file>`. **Authenticode non adottato** (certificato a pagamento): resta l'avviso SmartScreen al primo download da browser — rimandato, non previsto. | 0.11.0 |
| 2 | `extra_keep` in Bench | **«Tieni aperto» vince sempre**, anche in Bench; test `extra_keep_vince_su_bench`. | 0.11.0 |
| 3 | Helper elevato separato (named pipe) | **Non fatto, per scelta**: architettura diversa, sproporzionata per un tool personale. L'app chiede l'elevazione con «Riavvia come amministratore» (un prompt UAC per avvio). | rimandato |
| 4 | Docker/WSL | **Due caselle in Azioni rapide** (`kill_docker`, `kill_wsl`, default accesi), i18n IT/EN e tooltip. | 0.10.1 |
| 5 | `msedgewebview2` nella lista kill | **Rimosso da `KILL_APPS`** (lo usano Teams, Telegram, widget); test `msedgewebview2_non_piu_in_kill`; resta in `NO_RESTART` → classe «Gestito». | 0.10.1 |

Scelte di perimetro per la 1.0.0 (decise dall'utente):
- **Niente profili oltre Gaming/Bench** (niente Streaming/Inferenza/Lavoro) e **niente avvio automatico per gioco** con ripristino all'uscita.
- In sostituzione, dentro il perimetro 1.0: **Streaming Guard**, report **RAM/VRAM** prima → dopo, **confronto fra corse Bench** con cronologia.
- Finestra principale: `width`/`height` in `tauri.conf.json` applicati da Tauri 2 in pixel **fisici** → **1299×1119** (= 1039×895 logici a DPI 125%, la misura della finestra dell'utente) dalla 1.0.2.
- Rimasti fuori, senza scadenza: Authenticode e helper elevato separato (voci 1 e 3 qui sopra).
