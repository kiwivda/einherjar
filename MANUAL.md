# Manuale Einherjar

Einherjar (antico norreno: *coloro che combattono da soli*) è un'app Windows **portatile** che prima di giocare chiude processi e servizi non essenziali e dopo li rimette a posto — come gli einherjar, che a Valhalla cadono ogni sera e risorgono ogni mattina.

## Avvio e permessi

- Doppio clic su `einherjar.exe` (nessuna installazione, ~4,6 MB).
- Il badge in alto dice **Amministratore** o **Non amministratore**. Senza privilegi: le app si chiudono, i **servizi di Windows no** → compare il pulsante **«Riavvia come amministratore»** (UAC).
- Al primo avvio parte l'**onboarding** bloccante: benvenuto + scelta dei programmi da mettere in evidenza (si può esplicitamente saltare). Per rivederlo: **Advanced → Ripercorri onboarding**, oppure `"onboarded": false` nel config.

## Le tre schede

| Scheda | Cosa ci trovi |
|---|---|
| **Easy** | Kill 'em All · Bench · Ripristino · Dry run · riga degli interruttori |
| **Advanced** | I 5 interruttori di base, ricerca, tabella dei processi con regola per riga, numero di servizi che verrebbero fermati, «Ripercorri onboarding» |
| **Storia** | Il mito degli einherjar in tre tavole illustrate (IT/EN) |
| **?** | Questo manuale |

### I tre pulsanti

- **Kill 'em All (Gaming)** — chiude app e servizi non necessari: browser, telemetria, stampa, telefono, update, telemetria Intel/NVIDIA, VM; spegne Docker Desktop (`--quit`) e WSL (`wsl --shutdown`) con attesa; chiude Hermes (gateway + desktop) se l'interruttore «Tieni Hermes» è off. Salva app e servizi in `state.json`.
- **Bench** — come Kill 'em All, più gli **strumenti di misura**: Aquasuite, HWiNFO64, MSI Afterburner + RTSS + RTSSHooksLoader64, PresentMon, overlay/servizi NV display e GameInput. Serve per benchmark puliti; il Ripristino li riaccende.
- **Ripristino** — rilegge `state.json`, riavvia i servizi fermati e riapre le app chiuse (con il token utente, non elevato), poi Docker Desktop e Hermes gateway + desktop. WSL resta spento. Se la card è bordata d'oro c'è un ripristino in sospeso (data indicata sotto il titolo).
- **Dry run** — non chiude nulla: scrive solo il piano nel log.

### Gli interruttori (chip della schermata Easy)

Ogni interruttore risponde a una domanda sola: **in gaming lo tengo aperto o lo chiudo?** Acceso = **`Tieni aperto X`**, spento = **`Chiudi X`**. Lo stato vive in `config.json`: acceso → `extra_keep` (o flag di keep), spento → `extra_kill` (o flag di kill).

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
| Classe | `chiudi` (in lista nera) · `condizionale` (dipende da un interruttore: msedge, nvidia overlay, steam, sunshine/encoderserver) · `tieni` (protetto) · `gestito` (chiude solo il proprio albero o viene gestito a parte) · `nuovo` (sconosciuto: Einherjar non lo tocca) · `bench` (strumento di misura, chiuso solo in Bench) |
| Proc / MB | istanze e RAM occupata |
| Percorso | exe del processo |
| Regola | `chiudi` → aggiunge il nome a `extra_kill`; `tieni` → a `extra_keep`; `reset` → toglie la regola utente |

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
einherjar.exe --selftest [--print]
einherjar.exe --version
```

- `--dry-run`: piano senza effetti. `--json`: output JSON (uno solo, per script).
- I flag CLI valgono **solo per quella esecuzione**; la configurazione permanente sta in `config.json`.
- Un sottocomando sconosciuto apre la GUI (non dà errore): nei propri script usare solo quelli elencati.
- `--keep-hermes` è prudente quando il comando parte da un terminale Hermes (la sessione stessa verrebbe chiusa).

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
| `chips` | `{name, action}[]` | `[]` | interruttori in evidenza in Easy: `Tieni aperto` se il nome è in `extra_keep`, `Chiudi` se è in `extra_kill` (`action` rispecchia lo stato) |
| `onboarded` | bool | `false` | `false` → l'onboarding ricompare al prossimo avvio |

Regole per i nomi: minuscolo, **senza `.exe`** (es. `obs64`, `spotify`, `nvidia overlay`, `msedge`). Vale il confronto esatto sul nome del processo. La lista nera di sistema (`DENY_NAMES`) e la protezione dei servizi critici non sono modificabili dal config: non si rischiano RPC, DCOM, registro eventi, audio, ecc.

## state.json e log

- `%APPDATA%\Einherjar\state.json` — ripristino in sospeso: `active`, `since`, `updated`, `services[]`, `apps[{name, path, cmd}]`, `docker`, `wsl`, `hermes{killed, desktop_path, gateway}`, `bench`. Serve perché due run di fila o un run interrotto non facciano perdere i servizi fermi del primo.
- `%LOCALAPPDATA%\Einherjar\logs\`
  - `run-*.jsonl` (anche `dryrun-*.jsonl`) — un JSON per riga: `header`, `docker`, `wsl`, `hermes`, `kill`, `skip-deny`, `skip-self`, `svc`, `svc-fail`, `summary`;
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
| `fdPHost`, `RmSvc` restano fermi/lì | hanno dipendenze attive: succede anche con lo script PowerShell, innocuo |
| Restano ~230 processi invece di 100 | ~150 sono di sistema (sessione 0) e non si toccano; Hermes tenuto (`keep_hermes`) aggiunge ~45 processi |
| Il Ripristino non riapre un'app | controlla `restore-*.jsonl`: app avviate con comando vuoto o in `NO_RESTART` non si riaprono |
| Hermes non riparte dopo il ripristino | riavvialo dalla sua scorciatoia (il gateway parte a logon) |
| Non vedo l'overlay NVIDIA | «Tieni NVIDIA Overlay» deve essere on |
| Vuoi provare senza rischi | spunta **Dry run** e guarda il log del riepilogo |

## Versioni

SemVer (`vX.Y.Z`): storia in [CHANGELOG.md](CHANGELOG.md), licenza MIT in [LICENSE](LICENSE).
