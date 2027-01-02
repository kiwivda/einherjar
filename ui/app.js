const I18N = {
  it: {
    subtitle: "Gaming Mode", tabEasy: "Easy", tabAdv: "Advanced", tabLore: "Storia", tabHelp: "Manuale", rerunOnboard: "Ripercorri onboarding",
    obTitle: "Benvenuto in Einherjar",
    obIntro: "Einherjar chiude i programmi e i servizi che non servono prima di giocare (Kill 'em All, oppure Bench per i benchmark) e li rimette a posto dopo (Ripristino). Fermare i servizi di Windows richiede i diritti di amministratore: il pulsante in alto fa ripartire l'app elevata.",
    obStep2Title: "Cosa mettere in evidenza?",
    obStep2Text: "Questi sono i programmi del tuo PC che Einherjar non conosce ancora. Scegli quali vuoi tenere d'occhio e, per ognuno, se in gaming va chiuso, tenuto aperto o chiuso solo in Bench. Puoi anche non scegliere nulla: lo deciderai dopo dalla tabella Advanced.",
    obNone: "Salta: non metto nulla in evidenza",
    obConfirm: "Salva e inizia",
    obNext: "Avanti",
    obSkipNote: "Puoi aggiungerli in qualunque momento con «+ aggiungi» nella riga degli interruttori.",
    obPicked: "in evidenza:",
    elevate: "Riavvia come amministratore",
    adminOk: "Amministratore", adminNo: "Non amministratore",
    processes: "Processi", ramFree: "RAM libera", version: "Versione",
    cardGaming: "Kill 'em All", cardGamingSub: "Chiude tutto il superfluo per giocare",
    cardBench: "Bench 'em All", cardBenchSub: "Chiude i programmi marcati Bench",
    cardRestore: "Ripristino", cardRestoreSub: "Riapre app e servizi chiusi",
    dryRun: "Dry run (non chiude nulla)",
    running: "In corso...", done: "Completato",
    restoreNow: "Ripristina ora",
    bannerPending: "C'è un ripristino in sospeso (gaming/bench attivo dal ",
    pendingShort: "ripristino in sospeso dal",
    chipHint: "Clic: passa da Tieni aperto a Chiudi",
    chipHintExtra: "Clic: passa da Tieni aperto a Chiudi",
    chipKill: "Chiudi", chipKeep: "Tieni aperto",
    chipDel: "Togli questo interruttore e la sua regola",
    chipAdd: "aggiungi", chipAddHint: "Aggiungi un programma agli interruttori",
    chipAddPlaceholder: "nome processo (es. obs64)", chipAddOk: "ok",
    flagsTitle: "Azioni rapide",
    fOverlay: "Tieni aperto NVIDIA Overlay", fHermes: "Tieni aperto Hermes", fEdge: "Tieni aperto Edge",
    fSteam: "Chiudi Steam", fStream: "Tieni aperto Apollo/Sunshine", fDocker: "Chiudi Docker Desktop", fWsl: "Spegni WSL", fLogCmd: "Logga la command line completa (segreti mascherati)",
    searchPh: "Cerca processo...", refresh: "Aggiorna",
    colName: "Nome", colClass: "Classe", colProc: "Proc", colMb: "RAM (MB)", tipColMb: "Memoria RAM totale usata da questo programma", tipColMbSvc: "Memoria RAM del processo che ospita il servizio", tipSvcShared: "Processo condiviso (es. svchost): la RAM è quella dell'intero processo", fltAll: "Tutte le classi", tipProgFilter: "Filtra i processi per classe", tipSortName: "Ordina per nome", tipSortClass: "Ordina per classe", tipSortCount: "Ordina per numero di processi", tipSortPath: "Ordina per percorso", tipSortDisplay: "Ordina per descrizione", tipSortState: "Ordina per stato", tipSortRule: "Ordina per regola", fltSvcAll: "Tutti i servizi", tipSvcFilter: "Filtra i servizi per stato o regola", svcFltToStop: "Da fermare", svcFltBench: "Solo Bench", colPath: "Percorso", colAction: "Regola", colWhat: "Cosa fa", tipSortWhat: "Ordina per cosa fa", tipColWhat: "Spiegazione in chiaro: a cosa serve questa voce", whyWhat: "Cosa fa",
    actKill: "Chiudi", actKeep: "Tieni aperto", actBench: "Bench", actReset: "reset",
    clsKill: "Chiudi", clsCond: "Condizionale", clsKeep: "Tieni aperto", clsBench: "Chiudi per Bench", clsManaged: "Gestito", clsNew: "Nuovo",
    svcLabel: "servizi da fermare:", svcLabelBench: "servizi (bench):",
    subProg: "Programmi", subSvc: "Servizi",
    tipSubProg: "Tabella dei processi e regole", tipSubSvc: "Tabella dei servizi di Windows",
    colSvcName: "Servizio", colSvcDisplay: "Descrizione", colSvcState: "Stato", colSvcPid: "PID", tipColSvcPid: "Processo che ospita il servizio (— se fermo)",
    actStopSvc: "Ferma", actKeepSvc: "Tieni attivo",
    actStopSvcTip: "Verrà fermato da Kill 'em All", actKeepSvcTip: "Tenuto attivo: non viene fermato",
    svcRunning: "in esecuzione", svcStopped: "fermo",
    svcKeptLabel: "tenuti attivi", svcBenchTag: "Bench", clsSvcBenchTip: "Servizio di misura: fermato solo in Bench 'em All",
    svcSearchPh: "Cerca servizio...", tipSvcSearch: "Filtra i servizi per nome", tipRefreshSvc: "Rilegge l'elenco dei servizi",
    obDefaultsNote: "Sono già marcati dalle liste integrate: {n} programmi (classe Chiudi) e {m} servizi di Windows vengono spenti da Kill 'em All senza fare nulla. Li trovi in Advanced; i servizi si tolgono uno per uno dal pannello Servizi.",
    resBefore: "Processi prima", resAfter: "Processi dopo", resKilled: "Chiusi", resSvc: "Servizi fermi",
    resFreed: "Memoria liberata", resTime: "Tempo", resPartial: "Ripristino parziale — da riprovare:", resFree: "RAM libera prima → dopo",
    resNoAdmin: "Senza diritti di amministratore: i servizi di Windows NON sono stati fermati. Usa «Riavvia come amministratore» in alto e rilancia.", dryNote: "DRY-RUN: nessuna azione eseguita",
    restoredOk: "Ripristino completato", restoredApps: "App riaperte", restoredSvc: "Servizi riavviati",
    logPath: "Log",
    chipsTotal: "chiudi", chipsKeep: "tieni aperti", chipsNew: "nuovi",
    clsKillTip: "In lista nera o in extra_kill: viene chiuso da Kill 'em All",
    clsCondTip: "Dipende da un interruttore (Edge, Overlay NVIDIA, Steam, Apollo/Sunshine): si chiude o resta secondo il chip",
    clsKeepTip: "Protetto (extra_keep, deny-list di sistema o nomi noti come svchost, explorer, dwm): non viene mai toccato",
    clsBenchTip: "Marcato Bench: resta in Kill 'em All, si chiude solo in Bench 'em All",
    clsManagedTip: "Lo chiude una fase dedicata del motore (albero Hermes, Docker, WSL, script) e il Ripristino non lo riapre da solo",
    clsNewTip: "Sconosciuto a Einherjar: non viene toccato finche' non gli dai una regola (Chiudi / Tieni aperto)",
    clsCondStateTip: "Stato attuale deciso da Azioni rapide",
    actKillTip: "Chiudi il processo in gaming",
    actKeepTip: "Tieni aperto il processo in gaming",
    actBenchTip: "Si chiude solo in Bench 'em All",
    actResetTip: "Togli la regola e torna al default",
    tipElevate: "Riavvia l'app con permessi di amministratore",
    tipTabEasy: "Pulsanti principali: Kill 'em All, Bench, Ripristino",
    tipTabAdv: "Tabella processi, regole e azioni rapide",
    newProgOne: "nuovo programma sconosciuto — vedi Advanced", newProgMany: "nuovi programmi sconosciuti — vedi Advanced",
    newProgDotTip: "Ci sono processi sconosciuti: apri Advanced",
    tipTabLore: "Il mito degli Einherjar in tre tavole",
    tipTabHelp: "Questo manuale",
    tipLang: "Cambia lingua: italiano o English",
    tipGaming: "Chiude il superfluo per giocare e salva lo stato",
    tipBench: "Come Kill 'em All, più i programmi marcati Bench",
    tipRestore: "Riavvia servizi e app chiuse dall'ultimo intervento",
    tipDry: "Simula senza chiudere nulla, scrive solo il log",
    tipSearch: "Filtra la tabella per nome",
    tipRefresh: "Rilegge i processi in esecuzione",
    tipOnboard: "Riapre la scelta dei programmi in evidenza",
    tipFOverlay: "Tieni aperto NVIDIA Overlay durante il gaming",
    tipFHermes: "Tieni aperto Hermes durante il gaming",
    tipFEdge: "Tieni aperto Edge durante il gaming",
    tipFSteam: "Chiudi Steam durante il gaming",
    tipFStream: "Tieni aperto Apollo/Sunshine durante il gaming", tipFDocker: "Chiudi Docker Desktop (chiusura pulita --quit) durante il gaming", tipFWsl: "Spegni WSL (wsl --shutdown) durante il gaming", tipFLogCmd: "Scrive nel log la command line dei processi chiusi, con password e token mascherati",
    updTitle: "Aggiornamenti",
    updCurrent: "Versione attuale", updLatest: "Ultima release",
    updAvailable: "aggiornamento disponibile", updUpToDate: "Sei all'ultima versione.",
    updChecking: "Controllo gli aggiornamenti...",
    updCheck: "Controlla aggiornamenti", updGo: "Aggiorna e riavvia", updOpen: "Apri su GitHub", updClose: "Chiudi",
    updNotes: "Novit\u00e0",
    updKeeps: "Le impostazioni restano: config.json e i log non vengono toccati.",
    updDownloading: "Scarico l'aggiornamento...", updRestarting: "Riavvio per applicare l'aggiornamento...",
    updErrPrefix: "Non riuscito: ",
    tipVer: "Controlla gli aggiornamenti", tipVerNew: "Aggiornamento disponibile: ",
    tipUpdGo: "Scarica, sostituisce l'exe e riavvia", tipUpdCheck: "Rilegge l'ultima release su GitHub",
    tipUpdOpen: "Apre la pagina della release nel browser", tipUpdClose: "Chiude senza aggiornare",
    sessReady: "Pronto", sessGaming: "Gaming attivo", sessBench: "Bench attivo", sessPartial: "Ripristino parziale",
    tipSessReady: "Nessuna sessione attiva", tipSessGaming: "Gaming attivo: ripristina quando hai finito", tipSessBench: "Bench attivo: ripristina a misure finite", tipSessPartial: "Ripristino incompleto: riprova il ripristino",
    prevTitle: "Anteprima: cosa verrà chiuso", prevRun: "Esegui", tipPrevRun: "Esegue con le voci spuntate (togli la spunta per escludere solo stavolta)",
    prevApps: "Programmi", prevServices: "Servizi di Windows", prevExtras: "Azioni", prevNone: "Niente da chiudere in questa modalità.",
    prevDocker: "Docker Desktop: chiusura pulita", prevWsl: "WSL: spegnimento", prevHermes: "Hermes: chiusura",
    prevSummary: "Spuntati: {n} processi (~{mb} MB), {s} servizi", prevExcludedNote: "Le voci senza spunta restano attive solo per questa esecuzione.",
    whyTitle: "Perché questa voce?", whyClass: "Classe", whyReason: "Motivo", whyLive: "Decisione adesso",
    whyLiveKill: "In Gaming verrebbe chiuso.", whyLiveBench: "Chiuso solo in modalità Bench.", whyLiveKeep: "Resta aperto.",
    whyLiveCond: "Dipende dall'interruttore in Azioni rapide:", whyLiveNowKeep: "adesso resta aperto.", whyLiveNowKill: "adesso verrebbe chiuso.", tipWhy: "Perché è in questa classe?",
    "why_bench-user": "Marcato Bench da te (regola utente).", "why_bench-list": "Strumento di misura nella lista Bench integrata.",
    "why_keep-user": "Regola utente: tieni aperto.", "why_kill-user": "Regola utente: chiudi.",
    "why_deny-list": "Protetto: processo di sistema, sicurezza o utility di monitoraggio protetta.",
    "why_kill-list": "Nella lista dei programmi da chiudere.", "why_cond-flag": "Deciso dall'interruttore in Azioni rapide.",
    "why_no-restart": "Gestito: componente di Windows o di un'app (overlay/WebView), non si chiude.",
    why_known: "Conosciuto ma non in lista da chiudere: resta aperto.", why_new: "Non riconosciuto: resta aperto finché non gli assegni una regola.",
    "code_not-in-lists": "non previsto dalle liste", "code_request-start": "parte su richiesta", "code_still-stopped": "ancora fermo",
    "code_already-running": "già in esecuzione", "code_docker-missing": "non installato",
    code_empty: "percorso vuoto", "code_too-long": "percorso troppo lungo", "code_not-absolute": "percorso non assoluto", "code_not-exe": "non è un eseguibile",
    "code_temp-dir": "cartella temporanea", "code_system-dir": "cartella di sistema", code_hermes: "Hermes (gestito a parte)", "code_no-restart": "escluso dal ripristino", code_missing: "file non trovato",
    resFailedL: "Falliti", resGoneL: "Già chiusi", resChangedL: "PID cambiati", resExcludedL: "Esclusi", resSvcFailL: "Servizi non fermati", resRetry: "Riprova", resSkippedL: "Saltate",
    resRetryTip: "Riesegue la stessa modalità con le regole attuali", resPartialShort: "PARZIALE",
    fGuard: "Streaming Guard", tipFGuard: "Se c'è un client collegato allo streaming (Apollo/Sunshine), non chiude il host di streaming",
    resVram: "VRAM libera", resGuardOn: "Streaming Guard attivo: host di streaming lasciato aperto (client collegato).",
    prevGuardNote: "Streaming Guard attivo: il host di streaming non verrà toccato.",
    benchCmpTitle: "Confronto con il bench precedente", benchCmpPrev: "Corsa precedente", benchCmpRam: "RAM libera dopo", benchCmpVram: "VRAM libera dopo", benchCmpKilled: "Processi chiusi", benchCmpTime: "Tempo",
    benchCmpNone: "Nessuna corsa Bench precedente registrata: questa diventa il riferimento."
  },
  en: {
    subtitle: "Gaming Mode", tabEasy: "Easy", tabAdv: "Advanced", tabLore: "Lore", tabHelp: "Manual", rerunOnboard: "Re-run onboarding",
    obTitle: "Welcome to Einherjar",
    obIntro: "Einherjar closes programs and services you don't need before gaming (Kill 'em All, or Bench for benchmarks) and puts them back afterwards (Restore). Stopping Windows services requires administrator rights: the button at the top relaunches the app elevated.",
    obStep2Title: "What should be highlighted?",
    obStep2Text: "These are the programs on this PC Einherjar doesn't know yet. Pick the ones you want to watch and, for each, whether to close, keep open or close only in Bench while gaming. You can also pick none: you'll decide later from the Advanced table.",
    obNone: "Skip: highlight nothing for now",
    obConfirm: "Save and start",
    obNext: "Next",
    obSkipNote: "You can add them any time with «+ add» in the switches row.",
    obPicked: "highlighted:",
    adminOk: "Administrator", adminNo: "Not administrator",
    processes: "Processes", ramFree: "Free RAM", version: "Version",
    cardGaming: "Kill 'em All", cardGamingSub: "Closes everything useless before gaming",
    cardBench: "Bench 'em All", cardBenchSub: "Closes the programs marked Bench",
    cardRestore: "Restore", cardRestoreSub: "Reopens closed apps and services",
    dryRun: "Dry run (closes nothing)",
    running: "Running...", done: "Done",
    restoreNow: "Restore now",
    bannerPending: "Pending restore (gaming/bench active since ", pendingShort: "restore pending since",
    chipHint: "Click: toggles Keep open / Close",
    chipHintExtra: "Click: toggles Keep open / Close",
    chipKill: "Close", chipKeep: "Keep open",
    chipDel: "Remove this switch and its rule",
    chipAdd: "add", chipAddHint: "Add a program to the switches",
    chipAddPlaceholder: "process name (e.g. obs64)", chipAddOk: "ok",
    flagsTitle: "Quick actions",
    fOverlay: "Keep NVIDIA Overlay open", fHermes: "Keep Hermes open", fEdge: "Keep Edge open",
    fSteam: "Close Steam", fStream: "Keep Apollo/Sunshine open", fDocker: "Close Docker Desktop", fWsl: "Shut down WSL", fLogCmd: "Log full command line (secrets masked)",
    searchPh: "Search process...", refresh: "Refresh",
    colName: "Name", colClass: "Class", colProc: "Proc", colMb: "RAM (MB)", tipColMb: "Total RAM used by this program", tipColMbSvc: "RAM of the process hosting the service", tipSvcShared: "Shared process (e.g. svchost): RAM is for the whole process", fltAll: "All classes", tipProgFilter: "Filter processes by class", tipSortName: "Sort by name", tipSortClass: "Sort by class", tipSortCount: "Sort by process count", tipSortPath: "Sort by path", tipSortDisplay: "Sort by description", tipSortState: "Sort by state", tipSortRule: "Sort by rule", fltSvcAll: "All services", tipSvcFilter: "Filter services by state or rule", svcFltToStop: "To stop", svcFltBench: "Bench only", colPath: "Path", colAction: "Rule", colWhat: "What it does", tipSortWhat: "Sort by what it does", tipColWhat: "Plain explanation: what this item is for", whyWhat: "What it does",
    actKill: "Close", actKeep: "Keep open", actBench: "Bench", actReset: "reset",
    clsKill: "Close", clsCond: "Conditional", clsKeep: "Keep open", clsBench: "Close for Bench", clsManaged: "Managed", clsNew: "New",
    svcLabel: "services to stop:", svcLabelBench: "services (bench):",
    subProg: "Programs", subSvc: "Services",
    tipSubProg: "Process table and rules", tipSubSvc: "Windows services table",
    colSvcName: "Service", colSvcDisplay: "Description", colSvcState: "State", colSvcPid: "PID", tipColSvcPid: "Process hosting the service (— when stopped)",
    actStopSvc: "Stop", actKeepSvc: "Keep running",
    actStopSvcTip: "Will be stopped by Kill 'em All", actKeepSvcTip: "Kept running: not stopped",
    svcRunning: "running", svcStopped: "stopped",
    svcKeptLabel: "kept running", svcBenchTag: "Bench", clsSvcBenchTip: "Measuring service: stopped in Bench 'em All only",
    svcSearchPh: "Search service...", tipSvcSearch: "Filter services by name", tipRefreshSvc: "Re-read the service list",
    obDefaultsNote: "Built-in lists already mark: {n} programs (Close class) and {m} Windows services are stopped by Kill 'em All with no action needed. You find them in Advanced; services can be removed one by one from the Services panel.",
    resBefore: "Processes before", resAfter: "Processes after", resKilled: "Closed", resSvc: "Services stopped",
    resFreed: "Memory freed", resTime: "Time", resPartial: "Partial restore — still to retry:", resFree: "Free RAM before → after",
    resNoAdmin: "No administrator rights: Windows services were NOT stopped. Use «Restart as administrator» at the top and run again.", dryNote: "DRY-RUN: nothing was executed",
    restoredOk: "Restore completed", restoredApps: "Apps reopened", restoredSvc: "Services restarted",
    logPath: "Log",
    chipsTotal: "close", chipsKeep: "keep open", chipsNew: "new",
    clsKillTip: "On the blacklist or in extra_kill: closed by Kill 'em All",
    clsCondTip: "Depends on a switch (Edge, NVIDIA Overlay, Steam, Apollo/Sunshine): closed or kept by the chip",
    clsKeepTip: "Protected (extra_keep, system deny-list or known names like svchost, explorer, dwm): never touched",
    clsBenchTip: "Marked Bench: stays in Kill 'em All, closed in Bench 'em All only",
    clsManagedTip: "Closed by a dedicated engine phase (Hermes tree, Docker, WSL, scripts) and NOT reopened by Restore",
    clsNewTip: "Unknown to Einherjar: untouched until you give it a rule (Close / Keep open)",
    clsCondStateTip: "Current state set by Quick actions",
    actKillTip: "Close this process while gaming",
    actKeepTip: "Keep this process open while gaming",
    actBenchTip: "Closed in Bench 'em All only",
    actResetTip: "Remove the rule, back to default",
    tipElevate: "Relaunch the app as administrator",
    tipTabEasy: "Main buttons: Kill 'em All, Bench, Restore",
    tipTabAdv: "Process table, rules and quick actions",
    newProgOne: "unknown new program — see Advanced", newProgMany: "unknown new programs — see Advanced",
    newProgDotTip: "There are unknown processes: open Advanced",
    tipTabLore: "The Einherjar myth in three plates",
    tipTabHelp: "This manual",
    tipLang: "Switch language: italiano or English",
    tipGaming: "Closes everything useless and saves state",
    tipBench: "Like Kill 'em All, plus the programs marked Bench",
    tipRestore: "Restarts services and reopens closed apps",
    tipDry: "Simulates without closing anything, log only",
    tipSearch: "Filter the table by name",
    tipRefresh: "Re-read running processes",
    tipOnboard: "Reopen the highlighted-programs chooser",
    tipFOverlay: "Keep NVIDIA Overlay open while gaming",
    tipFHermes: "Keep Hermes open while gaming",
    tipFEdge: "Keep Edge open while gaming",
    tipFSteam: "Close Steam while gaming",
    tipFStream: "Keep Apollo/Sunshine open while gaming", tipFDocker: "Close Docker Desktop (clean --quit) while gaming", tipFWsl: "Shut down WSL (wsl --shutdown) while gaming", tipFLogCmd: "Write closed processes command line to the log, passwords and tokens masked",
    updTitle: "Updates",
    updCurrent: "Current version", updLatest: "Latest release",
    updAvailable: "update available", updUpToDate: "You are on the latest version.",
    updChecking: "Checking for updates...",
    updCheck: "Check for updates", updGo: "Update and restart", updOpen: "Open on GitHub", updClose: "Close",
    updNotes: "What's new",
    updKeeps: "Your settings stay: config.json and logs are not touched.",
    updDownloading: "Downloading the update...", updRestarting: "Restarting to apply the update...",
    updErrPrefix: "Failed: ",
    tipVer: "Check for updates", tipVerNew: "Update available: ",
    tipUpdGo: "Downloads, swaps the exe and restarts", tipUpdCheck: "Re-reads the latest release on GitHub",
    tipUpdOpen: "Opens the release page in the browser", tipUpdClose: "Closes without updating",
    sessReady: "Ready", sessGaming: "Gaming active", sessBench: "Bench active", sessPartial: "Partial restore",
    tipSessReady: "No active session", tipSessGaming: "Gaming active: restore when you are done", tipSessBench: "Bench active: restore when measurements are done", tipSessPartial: "Restore incomplete: retry the restore",
    prevTitle: "Preview: what will be closed", prevRun: "Run", tipPrevRun: "Runs the ticked items (untick to skip for this run only)",
    prevApps: "Programs", prevServices: "Windows services", prevExtras: "Actions", prevNone: "Nothing to close in this mode.",
    prevDocker: "Docker Desktop: clean quit", prevWsl: "WSL: shut down", prevHermes: "Hermes: close",
    prevSummary: "Ticked: {n} processes (~{mb} MB), {s} services", prevExcludedNote: "Unticked items stay open for this run only.",
    whyTitle: "Why this item?", whyClass: "Class", whyReason: "Reason", whyLive: "Decision now",
    whyLiveKill: "Would be closed in Gaming.", whyLiveBench: "Closed in Bench mode only.", whyLiveKeep: "Stays open.",
    whyLiveCond: "Depends on the switch in Quick actions:", whyLiveNowKeep: "right now it stays open.", whyLiveNowKill: "right now it would be closed.", tipWhy: "Why is it in this class?",
    "why_bench-user": "Marked Bench by you (user rule).", "why_bench-list": "Measurement tool in the built-in Bench list.",
    "why_keep-user": "User rule: keep open.", "why_kill-user": "User rule: close.",
    "why_deny-list": "Protected: system process, security or protected monitoring utility.",
    "why_kill-list": "In the list of programs to close.", "why_cond-flag": "Decided by the switch in Quick actions.",
    "why_no-restart": "Managed: Windows or app component (overlay/WebView), not closed.",
    why_known: "Known but not in a close list: stays open.", why_new: "Unrecognised: stays open until you give it a rule.",
    "code_not-in-lists": "not in the lists", "code_request-start": "start on demand", "code_still-stopped": "still stopped",
    "code_already-running": "already running", "code_docker-missing": "not installed",
    code_empty: "empty path", "code_too-long": "path too long", "code_not-absolute": "relative path", "code_not-exe": "not an executable",
    "code_temp-dir": "temp folder", "code_system-dir": "system folder", code_hermes: "Hermes (handled separately)", "code_no-restart": "excluded from restore", code_missing: "file not found",
    resFailedL: "Failed", resGoneL: "Already closed", resChangedL: "PID changed", resExcludedL: "Excluded", resSvcFailL: "Services not stopped", resRetry: "Retry", resSkippedL: "Skipped",
    resRetryTip: "Runs the same mode again with current rules", resPartialShort: "PARTIAL",
    fGuard: "Streaming Guard", tipFGuard: "If a streaming client is connected (Apollo/Sunshine), the streaming host is never closed",
    resVram: "Free VRAM", resGuardOn: "Streaming Guard active: streaming host left open (client connected).",
    prevGuardNote: "Streaming Guard active: the streaming host will not be touched.",
    benchCmpTitle: "Comparison with previous bench", benchCmpPrev: "Previous run", benchCmpRam: "Free RAM after", benchCmpVram: "Free VRAM after", benchCmpKilled: "Processes closed", benchCmpTime: "Time",
    benchCmpNone: "No previous Bench run recorded: this one becomes the baseline."
  }
};

let lang = "it";
let cfg = null;
let rows = [];
let view = "easy";
let busy = false;
let sys = null;
const T = () => I18N[lang];
const $ = (id) => document.getElementById(id);

function tr(key) { return (T()[key] ?? key); }

function applyLang() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = tr(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-ph]").forEach(el => { el.placeholder = tr(el.dataset.i18nPh); });
  document.querySelectorAll("[data-i18n-title]").forEach(el => { el.title = tr(el.dataset.i18nTitle); });
  updTitle();
  if (rows && rows.length) updateNewDot();
  if (svcRows.length) renderSvcTable();
  const um = $("updModal");
  if (um && !um.classList.contains("hidden")) renderUpdateModal(false);
  if (!$("prevModal").classList.contains("hidden")) renderPreview();
  if (!$("whyModal").classList.contains("hidden")) renderWhy();
  $("langBtn").textContent = lang.toUpperCase();
  renderBadge(); renderBanner(); renderChips(); renderResult(); renderRows();
  if (view === "lore") renderLore();
  if (view === "help") renderHelp();
  if (!$("onboard").classList.contains("hidden")) obRender();
}

function renderBadge() {
  const b = $("adminBadge");
  if (!sys) return;
  b.className = "badge " + (sys.admin ? "ok" : "warn");
  b.textContent = sys.admin ? tr("adminOk") : tr("adminNo");
  $("elevBtn").classList.toggle("hidden", !!sys.admin);
  const sb = $("sessBadge");
  if (sb) {
    let key = "sessReady", tip = "tipSessReady", cl = "ok";
    if (sys.state_active && sys.state_partial) { key = "sessPartial"; tip = "tipSessPartial"; cl = "hot"; }
    else if (sys.state_active && sys.state_bench) { key = "sessBench"; tip = "tipSessBench"; cl = "warn"; }
    else if (sys.state_active) { key = "sessGaming"; tip = "tipSessGaming"; cl = "warn"; }
    sb.className = "badge " + cl;
    sb.textContent = tr(key);
    sb.title = tr(tip);
  }
}

// ---- modali: apertura/chiusura con focus e ARIA ----
function openModal(el) {
  if (!el) return;
  lastFocus = document.activeElement;
  el.classList.remove("hidden");
  const f = el.querySelector("button, input, select, [tabindex]");
  if (f) setTimeout(() => { try { f.focus(); } catch (e) {} }, 30);
}
function closeModal(el) {
  if (!el) return;
  el.classList.add("hidden");
  if (lastFocus && lastFocus.focus) { try { lastFocus.focus(); } catch (e) {} }
  lastFocus = null;
}

// ---- "Perché questa voce?" ----
function whyLive(r) {
  if (r.class === "cond") {
    const st = condState(r.name);
    return { text: tr("whyLiveCond") + " " + (st === "keep" ? tr("whyLiveNowKeep") : tr("whyLiveNowKill")), bad: st === "kill" };
  }
  if (r.class === "kill") return { text: tr("whyLiveKill"), bad: true };
  if (r.class === "bench") return { text: tr("whyLiveBench"), bad: true };
  return { text: tr("whyLiveKeep"), bad: false };
}
function renderWhy() {
  const r = (rows || []).find(x => x.name === whyName);
  if (!r) return;
  const reasonKey = "why_" + (r.reason || "new");
  const reason = tr(reasonKey) === reasonKey ? escHtml(r.reason || "") : tr(reasonKey);
  const live = whyLive(r);
  $("whyTitle").textContent = r.name + " — " + tr("whyTitle");
  $("whyBody").innerHTML = `
    <ul class="why-list">
      <li><span class="why-k">${tr("whyClass")}:</span> ${badgeFor(r)}</li>
      <li><span class="why-k">${tr("whyReason")}:</span> ${reason}</li>
      ${descOf(r) ? `<li><span class="why-k">${tr("whyWhat")}:</span> ${escHtml(descOf(r))}</li>` : ""}
    </ul>
    <div class="why-live ${live.bad ? "bad" : ""}"><b>${tr("whyLive")}:</b> ${escHtml(live.text)}</div>`;
}
function openWhy(name) {
  whyName = name;
  renderWhy();
  openModal($("whyModal"));
}

// ---- anteprima/conferma con esclusione per la singola corsa ----
async function openPreview(mode) {
  if (busy) return;
  if ($("chkDry").checked) { doRun(mode, []); return; }
  let p;
  try {
    p = await window.__TAURI__.core.invoke("plan_preview", { mode });
  } catch (e) {
    doRun(mode, []);
    return;
  }
  prevState = { mode, p };
  renderPreview();
  openModal($("prevModal"));
}
function renderPreview() {
  if (!prevState) return;
  const { mode, p } = prevState;
  const findDesc = (name) => {
    const k = (name || "").toLowerCase();
    const rr = (rows || []).find(x => x.name.toLowerCase() === k);
    if (rr) return descOf(rr);
    const ss = (svcRows || []).find(x => x.name.toLowerCase() === k);
    if (ss) return svcDescOf(ss);
    return "";
  };
  const row = (it) => {
    const d = findDesc(it.name);
    return `<label class="prev-row"${d ? ` title="${escHtml(d)}"` : ""}><input type="checkbox" checked data-excl="${escHtml(it.name)}" /><span class="nm">${escHtml(it.name)}${it.count > 1 ? " ×" + it.count : ""}</span><span class="mb">${it.mb ? it.mb + " MB" : ""}</span></label>`;
  };
  const parts = [];
  parts.push(`<div class="prev-group"><h3>${tr("prevApps")} — ${p.apps.length}</h3>${p.apps.length ? p.apps.map(row).join("") : `<div class="prev-none">${tr("prevNone")}</div>`}</div>`);
  const extra = [];
  if (p.docker) extra.push(`<label class="prev-row"><input type="checkbox" checked data-excl="docker" /><span class="nm">${tr("prevDocker")}</span></label>`);
  if (p.wsl) extra.push(`<label class="prev-row"><input type="checkbox" checked data-excl="wsl" /><span class="nm">${tr("prevWsl")}</span></label>`);
  if (p.hermes) extra.push(`<label class="prev-row"><input type="checkbox" checked data-excl="hermes" /><span class="nm">${tr("prevHermes")}</span></label>`);
  if (extra.length) parts.push(`<div class="prev-group"><h3>${tr("prevExtras")}</h3>${extra.join("")}</div>`);
  parts.push(`<div class="prev-group"><h3>${tr("prevServices")} — ${p.services.length}</h3>${p.services.length ? p.services.map(row).join("") : `<div class="prev-none">${tr("prevNone")}</div>`}</div>`);
  $("prevBody").innerHTML = parts.join("") + `<div class="prev-none">${tr("prevExcludedNote")}</div>` + (p.guard_active ? `<div class="prev-none"><b>${tr("prevGuardNote")}</b></div>` : "");
  decorateChecks($("prevBody"));
  $("prevBody").querySelectorAll("input[data-excl]").forEach(cb => cb.addEventListener("change", updatePrevSummary));
  $("prevTitle").textContent = (mode === "bench" ? tr("cardBench") : tr("cardGaming")) + " — " + tr("prevTitle");
  updatePrevSummary();
}
function updatePrevSummary() {
  if (!prevState) return;
  const { p } = prevState;
  const sel = new Set();
  document.querySelectorAll("#prevBody input[data-excl]:checked").forEach(cb => sel.add(cb.dataset.excl.toLowerCase()));
  let n = 0, mb = 0, sv = 0;
  p.apps.forEach(a => { if (sel.has(a.name.toLowerCase())) { n += a.count; mb += a.mb; } });
  p.services.forEach(x => { if (sel.has(x.name.toLowerCase())) sv++; });
  const el = $("prevSum");
  if (el) el.textContent = tr("prevSummary").replace("{n}", n).replace("{mb}", mb).replace("{s}", sv);
}

function renderBanner() {
  const on = !!(sys && sys.state_active);
  const card = $("btnRestore");
  const meta = $("metaRestore");
  if (!card || !meta) return;
  card.classList.toggle("pending", on);
  // la card diventa essa stessa il ripristino: niente banner duplicato
  if (on) meta.textContent = tr("pendingShort") + " " + (sys.state_since || "").slice(0, 16).replace("T", " ");
  else if (bootWarn) meta.textContent = bootWarn;
  else meta.textContent = "";
}

function flagDefaults() {
  return { keep_overlay: true, keep_hermes: false, keep_edge: false, kill_steam: false, keep_streaming: false, kill_docker: true, kill_wsl: true };
}

// Interruttore = "tieni aperto questo programma in gaming?"
//   ON  (chip acceso)  -> "Tieni aperto <nome>"  -> extra_keep / flag di keep
//   OFF (chip spento)  -> "Chiudi <nome>"        -> extra_kill / flag di kill
// Per Steam il flag e' kill_steam (invertito): ON = "Tieni aperto Steam" = kill_steam false.
const BASE_CHIPS = [
  { key: "keep_overlay", name: "NVIDIA Overlay", keepOn: true },
  { key: "keep_hermes", name: "Hermes", keepOn: true },
  { key: "keep_edge", name: "Edge", keepOn: true },
  { key: "kill_steam", name: "Steam", keepOn: false },
  { key: "keep_streaming", name: "Apollo/Sunshine", keepOn: true },
  { key: "kill_docker", name: "Docker", keepOn: false },
  { key: "kill_wsl", name: "WSL", keepOn: false }
];

function chipIsOn(c) { return c.keepOn ? !!cfg.flags[c.key] : !cfg.flags[c.key]; }
function chipLabel(on, name) { return (on ? tr("chipKeep") : tr("chipKill")) + " " + name; }

// La riga dei chip si costruisce cosi':
// 1) interruttori di base (solo se il software esiste su questo PC, o se il valore
//    e' stato cambiato dal default: cosi' un chip non sparisce se un'app e' chiusa)
// 2) interruttori scelti dall'utente (cfg.chips: on/off + x per rimuovere)
// 3) regole extra non promosse (on/off + x per togliere la regola)
// 4) "+" per aggiungere un programma a mano
function renderChips() {
  if (!cfg) { $("flagChips").innerHTML = ""; return; }
  const def = flagDefaults();
  const present = (sys && sys.flags_present) || [];
  cfg.extra_kill = cfg.extra_kill || [];
  cfg.extra_keep = cfg.extra_keep || [];
  const out = [];
  BASE_CHIPS.forEach(c => {
    const on = chipIsOn(c);
    const defOn = c.keepOn ? def[c.key] : !def[c.key];
    if (!present.includes(c.key) && on === defOn) return;
    out.push(`<button class="chip chipbtn ${on ? "chip-on" : "chip-off"}" data-flag="${c.key}" title="${tr("chipHint")}">${chipLabel(on, c.name)}</button>`);
  });
  const chips = cfg.chips || [];
  chips.forEach((c, i) => {
    const on = cfg.extra_keep.includes(c.name);
    out.push(`<span class="chipwrap"><button class="chip chipbtn ${on ? "chip-on" : "chip-off"}" data-uchip="${i}" title="${tr("chipHint")}">${chipLabel(on, escHtml(c.name))}</button><button class="chipx" data-udel="${i}" title="${tr("chipDel")}">✕</button></span>`);
  });
  const promoted = new Set(chips.map(c => c.name));
  const extraNames = Array.from(new Set([...cfg.extra_kill, ...cfg.extra_keep])).filter(n => !promoted.has(n));
  extraNames.forEach(n => {
    const on = cfg.extra_keep.includes(n);
    out.push(`<span class="chipwrap"><button class="chip chipbtn chip-extra ${on ? "chip-on" : "chip-off"}" data-extra-toggle="${escHtml(n)}" title="${tr("chipHint")}">${chipLabel(on, escHtml(n))}</button><button class="chipx" data-extra-del="${escHtml(n)}" title="${tr("chipDel")}">✕</button></span>`);
  });
  out.push(`<button class="chip chipbtn chip-add" id="chipAdd" title="${tr("chipAddHint")}">+ ${tr("chipAdd")}</button>`);
  $("flagChips").innerHTML = out.join("");
}

// Allinea i chips (e le regole) al modello unico: ogni chip sta in extra_keep (ON)
// oppure in extra_kill (OFF). Serve a migrare i config della 0.2.8.
function normalizeChips() {
  if (!cfg) return;
  cfg.chips = cfg.chips || [];
  cfg.extra_kill = cfg.extra_kill || [];
  cfg.extra_keep = cfg.extra_keep || [];
  cfg.chips.forEach(c => {
    if (cfg.extra_keep.includes(c.name)) {
      c.action = "keep";
      cfg.extra_kill = cfg.extra_kill.filter(x => x !== c.name);
    } else {
      c.action = "kill";
      if (!cfg.extra_kill.includes(c.name)) cfg.extra_kill.push(c.name);
    }
  });
}

function addChipPressed() {
  const cur = document.getElementById("chipForm");
  if (cur) { cur.remove(); return; }
  const ensure = rows && rows.length ? Promise.resolve() : refreshRows();
  ensure.then(() => {
    const names = Array.from(new Set((rows || []).map(r => r.name))).sort();
    const dl = document.createElement("datalist");
    dl.id = "procNames";
    dl.innerHTML = names.map(n => `<option value="${escHtml(n)}"></option>`).join("");
    const wrap = document.createElement("span");
    wrap.id = "chipForm";
    wrap.className = "chipform";
    wrap.innerHTML = `
      <input id="chipNewName" class="chipinput" list="procNames" placeholder="${tr("chipAddPlaceholder")}" />
      <select id="chipNewAction" class="chipinput">
        <option value="kill">${tr("chipKill")}</option>
        <option value="keep">${tr("chipKeep")}</option>
      </select>
      <button id="chipNewOk" class="btn small primary">${tr("chipAddOk")}</button>`;
    wrap.appendChild(dl);
    $("flagChips").appendChild(wrap);
    $("chipNewName").focus();
    const commit = async () => {
      const name = ($("chipNewName").value || "").trim().toLowerCase().replace(/\.exe$/, "");
      const action = $("chipNewAction").value === "keep" ? "keep" : "kill";
      if (!name) return;
      cfg.chips = cfg.chips || [];
      const ex = cfg.chips.find(c => c.name === name);
      if (ex) ex.action = action; else cfg.chips.push({ name, action });
      // stato: ON = tieni aperto (extra_keep), OFF = chiudi (extra_kill)
      cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
      cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
      if (action === "keep") cfg.extra_keep.push(name); else cfg.extra_kill.push(name);
      await saveCfg();
      renderChips();
      if (view === "adv") refreshRows();
    };
    $("chipNewOk").addEventListener("click", commit);
    $("chipNewName").addEventListener("keydown", (e) => { if (e.key === "Enter") commit(); });
  });
}

function toggleChip(btn) {
  if (!cfg) return;
  cfg.chips = cfg.chips || [];
  cfg.extra_kill = cfg.extra_kill || [];
  cfg.extra_keep = cfg.extra_keep || [];
  // stato unico: keep=true -> "Tieni aperto" (extra_keep), false -> "Chiudi" (extra_kill)
  const setKeep = (name, keep) => {
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
    if (keep) cfg.extra_keep.push(name); else cfg.extra_kill.push(name);
  };
  if (btn.dataset.flag) {
    cfg.flags[btn.dataset.flag] = !cfg.flags[btn.dataset.flag];
  } else if (btn.id === "chipAdd") {
    addChipPressed();
    return;
  } else if (btn.dataset.uchip !== undefined) {
    const c = cfg.chips[Number(btn.dataset.uchip)];
    if (!c) return;
    const wasOn = cfg.extra_keep.includes(c.name);
    setKeep(c.name, !wasOn);
    c.action = !wasOn ? "keep" : "kill";
  } else if (btn.dataset.udel !== undefined) {
    const idx = Number(btn.dataset.udel);
    const c = cfg.chips[idx];
    if (!c) return;
    cfg.chips.splice(idx, 1);
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== c.name);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== c.name);
  } else if (btn.dataset.extraToggle !== undefined) {
    const n = btn.dataset.extraToggle;
    setKeep(n, !cfg.extra_keep.includes(n));
  } else if (btn.dataset.extraDel !== undefined) {
    const n = btn.dataset.extraDel;
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== n);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== n);
  } else return;
  saveCfg().then(() => {
    applyCfgToInputs();
    renderChips();
    if (view === "adv") refreshRows();
  });
}

// ---------------------------------------------------------------- ICONE
const MJ_SVG = `<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="2.4" y="3.6" width="19.2" height="6.6" rx="2"/><rect x="9.4" y="9.2" width="5.2" height="10.6" rx="1.7"/><circle cx="12" cy="20.4" r="1.7"/></svg>`;
const RESET_SVG = `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4.4v4.4h4.4"/></svg>`;

// Sostituisce la casella nativa con una "Mjolnir": alta se spenta, abbassata se attiva.
function decorateChecks(rootEl) {
  (rootEl || document).querySelectorAll("label.chk > input[type=checkbox], label.ob-chk > input[type=checkbox]").forEach(inp => {
    if (inp.nextElementSibling && inp.nextElementSibling.classList && inp.nextElementSibling.classList.contains("mj")) return;
    const s = document.createElement("span");
    s.className = "mj";
    s.setAttribute("aria-hidden", "true");
    s.innerHTML = MJ_SVG;
    inp.after(s);
  });
}

// Stato attuale delle classi condizionali = quello impostato in Azioni rapide.
function condState(name) {
  if (!cfg) return "kill";
  const f = cfg.flags;
  switch (name) {
    case "msedge": return f.keep_edge ? "keep" : "kill";
    case "nvidia overlay": return f.keep_overlay ? "keep" : "kill";
    case "steam": return f.kill_steam ? "kill" : "keep";
    case "sunshine":
    case "sunshinesvc":
    case "apollo":
    case "encoderserver": return f.keep_streaming ? "keep" : "kill";
    default: return "kill";
  }
}

function badgeFor(r) {
  if (r.class === "cond") {
    const st = condState(r.name);
    return `<span class="badge-cls cls-${st}" title="${tr("clsCondStateTip")}">${tr(st === "keep" ? "clsKeep" : "clsKill")}</span>`;
  }
  return clsBadge(r.class);
}

function clsBadge(c) {
  const map = { kill: "clsKill", cond: "clsCond", keep: "clsKeep", bench: "clsBench", managed: "clsManaged", new: "clsNew" };
  const tip = { kill: "clsKillTip", cond: "clsCondTip", keep: "clsKeepTip", bench: "clsBenchTip", managed: "clsManagedTip", new: "clsNewTip" };
  const key = map[c] ? c : "new";
  return `<span class="badge-cls cls-${c}" title="${tr(tip[key]).replace(/"/g, "&quot;")}">${tr(map[key])}</span>`;
}

function rowActions(name) {
  const inKill = cfg.extra_kill.includes(name);
  const inKeep = cfg.extra_keep.includes(name);
  const inBench = (cfg.extra_bench || []).includes(name);
  return { inKill, inKeep, inBench };
}

const CLASS_RANK = { new: 0, kill: 1, cond: 2, bench: 3, keep: 4, managed: 5 };
let progSort = { key: "", dir: 1 };
let svcSort = { key: "name", dir: 1 };

function sortList(list, st, getters) {
  if (!st.key || !getters[st.key]) return list;
  const g = getters[st.key];
  return list.slice().sort((a, b) => {
    const x = g(a), y = g(b);
    if (typeof x === "string" || typeof y === "string") return String(x).localeCompare(String(y), "it") * st.dir;
    return ((x || 0) - (y || 0)) * st.dir;
  });
}

function paintSort(tableSel, st) {
  document.querySelectorAll(tableSel + " th[data-sort]").forEach(th => {
    th.classList.remove("sorted-asc", "sorted-desc");
    if (th.dataset.sort === st.key) th.classList.add(st.dir > 0 ? "sorted-asc" : "sorted-desc");
  });
}

function bindSort(tableSel, st, rerender) {
  document.querySelectorAll(tableSel + " th[data-sort]").forEach(th => {
    th.addEventListener("click", () => {
      const k = th.dataset.sort;
      if (st.key === k) { st.dir = -st.dir; } else { st.key = k; st.dir = (k === "mb" || k === "pid" || k === "count" || k === "running" || k === "kept" || k === "class") ? -1 : 1; }
      rerender();
    });
  });
}

function descOf(r) { return (lang === "en" ? (r.desc_en || r.desc_it) : (r.desc_it || r.desc_en)) || ""; }
function svcDescOf(r) { return descOf(r) || r.display || ""; }

const PROG_GET = {
  name: r => r.name.toLowerCase(),
  class: r => CLASS_RANK[r.class] ?? 9,
  count: r => r.count,
  mb: r => r.mb,
  path: r => (r.path || "").toLowerCase(),
  desc: r => descOf(r).toLowerCase(),
};
const SVC_GET = {
  name: r => r.name.toLowerCase(),
  display: r => (r.display || "").toLowerCase(),
  desc: r => svcDescOf(r).toLowerCase(),
  running: r => (r.running ? 1 : 0),
  pid: r => r.pid || 0,
  mb: r => r.mb || 0,
  kept: r => (r.kept ? 0 : 1),
};

function renderRows() {
  const q = ($("search").value || "").toLowerCase();
  const clsF = ($("progClass") && $("progClass").value) || "all";
  const tb = $("tbody");
  let list = rows.filter(r => (!q || r.name.includes(q) || (r.path || "").toLowerCase().includes(q) || descOf(r).toLowerCase().includes(q))
    && (clsF === "all" || r.class === clsF));
  list = sortList(list, progSort, PROG_GET);
  paintSort("#progTable", progSort);
  tb.innerHTML = list.map(r => {
    const { inKill, inKeep, inBench } = rowActions(r.name);
    const hasRule = inKill || inKeep || inBench;
    const benchOn = inBench || r.class === "bench";
    const nm = escHtml(r.name);
    const act = `<div class="rulebtns">
      <button class="btn small rulebtn ${inKill ? "on" : ""}" data-act="kill" data-name="${nm}" title="${tr("actKillTip")}">${tr("actKill")}</button>
      <button class="btn small rulebtn ${inKeep ? "on" : ""}" data-act="keep" data-name="${nm}" title="${tr("actKeepTip")}">${tr("actKeep")}</button>
      <button class="btn small rulebtn benchbtn ${benchOn ? "on" : ""}" data-act="bench" data-name="${nm}" title="${tr("actBenchTip")}">${tr("actBench")}</button>
      <button class="btn small resetbtn ${hasRule ? "on" : ""}" data-act="reset" data-name="${nm}" title="${tr("actResetTip")}" aria-label="${tr("actReset")}"${hasRule ? "" : " disabled"}>${RESET_SVG}</button>
    </div>`;
    return `<tr>
      <td>${nm}${inKill ? " *" : ""}${inKeep ? " †" : ""}</td>
      <td>${badgeFor(r)}<button class="why-btn" data-why="${nm}" title="${tr("tipWhy")}" aria-label="${tr("tipWhy")}">?</button></td>
      <td class="num">${r.count}</td>
      <td class="num">${r.mb}</td>
      <td class="path" title="${escHtml(r.path || "")}">${escHtml(r.path || "")}</td>
      <td class="desc" title="${escHtml(descOf(r))}">${escHtml(descOf(r) || "—")}</td>
      <td class="rulecell">${act}</td>
    </tr>`;
  }).join("");
  // conteggi
  const counts = { kill: 0, keep: 0, new: 0 };
  rows.forEach(r => { if (counts[r.class] !== undefined) counts[r.class]++; });
  $("classCounts").innerHTML = `<span class="chip">${counts.kill} ${tr("chipsTotal")}</span><span class="chip">${counts.keep} ${tr("chipsKeep")}</span><span class="chip">${counts.new} ${tr("chipsNew")}</span>`;
}

async function refreshRows() {
  try {
    rows = await window.__TAURI__.core.invoke("classify");
    renderRows();
    updateNewDot();
  } catch (e) { console.error(e); }
}

// Processi sconosciuti (classe "nuovo"): pallino sul tab Advanced + avviso nel footer.
function updateNewDot() {
  const n = (rows || []).filter(r => r.class === "new").length;
  const d = $("advDot");
  if (d) d.classList.toggle("hidden", n === 0);
  const sm = $("statusMsg");
  if (sm) sm.textContent = n ? `${n} ${n === 1 ? tr("newProgOne") : tr("newProgMany")}` : "";
  const ta = $("tabAdv");
  if (ta) ta.title = n ? tr("newProgDotTip") : tr("tipTabAdv");
}

async function refreshStats() {
  try {
    sys = await window.__TAURI__.core.invoke("system_state");
    $("stProc").textContent = sys.processes;
    $("stRam").textContent = (sys.ram_free_mb / 1024).toFixed(1) + " / " + (sys.ram_total_mb / 1024).toFixed(1) + " GB";
    $("footVer").textContent = "v" + sys.version;
    $("paths").textContent = sys.data_dir;
    renderBadge();
    renderBanner();
    if (!document.getElementById("chipForm")) renderChips();
  } catch (e) { console.error(e); }
}

let svcRows = [];
let advTab = "prog";
let prevState = null;
let whyName = null;
let lastRunMode = "gaming";
let lastFocus = null;

async function refreshSvcs() {
  try {
    svcRows = await window.__TAURI__.core.invoke("service_table") || [];
    renderSvcTable();
  } catch (e) { console.error(e); }
}

function svcIsKept(name) { return ((cfg && cfg.extra_keep_svc) || []).some(x => x.toLowerCase() === name.toLowerCase()); }

function renderSvcTable() {
  const q = (($("svcSearch") && $("svcSearch").value) || "").toLowerCase();
  const kept = svcRows.filter(r => r.kept).length;
  const toStop = svcRows.filter(r => r.running && !r.kept).length;
  const c = $("svcCount");
  if (c) c.textContent = `${tr("svcLabel")} ${toStop}` + (kept ? ` · ${kept} ${tr("svcKeptLabel")}` : "");
  const kc = $("svcKeptCount");
  if (kc) kc.textContent = kept ? `${kept} ${tr("svcKeptLabel")}` : "";
  const tb = $("svcTbody");
  if (!tb) return;
  const flt = ($("svcFilter") && $("svcFilter").value) || "all";
  let list = svcRows.filter(r => (!q || r.name.toLowerCase().includes(q) || (r.display || "").toLowerCase().includes(q) || descOf(r).toLowerCase().includes(q))
    && (flt === "all"
      || (flt === "running" && r.running)
      || (flt === "stopped" && !r.running)
      || (flt === "kept" && r.kept)
      || (flt === "toStop" && r.running && !r.kept)
      || (flt === "bench" && r.bench)));
  list = sortList(list, svcSort, SVC_GET);
  paintSort("#svcTable", svcSort);
  tb.innerHTML = list.map(r => `<tr>
      <td>${escHtml(r.name)}${r.bench ? ` <span class="badge-cls cls-svcbench" title="${tr("clsSvcBenchTip")}">${tr("svcBenchTag")}</span>` : ""}</td>
      <td>${r.running ? `<span class="svc-state-run">${tr("svcRunning")}</span>` : `<span class="svc-state-off">${tr("svcStopped")}</span>`}</td>
      <td class="num" title="${tr("tipColSvcPid")}">${r.running && r.pid ? r.pid : "—"}</td>
      <td class="num">${r.running ? `<span title="${r.shared ? tr("tipSvcShared") : tr("tipColMbSvc")}">${Math.round(r.mb || 0)}</span>` : "—"}</td>
      <td class="desc" title="${escHtml(r.display)}">${escHtml(svcDescOf(r))}</td>
      <td class="rulecell"><div class="rulebtns">
        <button class="btn small rulebtn ${r.kept ? "" : "on"}" data-svc-act="stop" data-svc="${escHtml(r.name)}" title="${tr("actStopSvcTip")}">${tr("actStopSvc")}</button>
        <button class="btn small rulebtn ${r.kept ? "on" : ""}" data-svc-act="keep" data-svc="${escHtml(r.name)}" title="${tr("actKeepSvcTip")}">${tr("actKeepSvc")}</button>
        <button class="btn small resetbtn ${r.kept ? "on" : ""}" data-svc-act="reset" data-svc="${escHtml(r.name)}" title="${tr("actResetTip")}" aria-label="${tr("actReset")}"${r.kept ? "" : " disabled"}>${RESET_SVG}</button>
      </div></td>
    </tr>`).join("");
}

function setAdvTab(tab) {
  advTab = tab === "svc" ? "svc" : "prog";
  $("advProg").classList.toggle("hidden", advTab !== "prog");
  $("advSvc").classList.toggle("hidden", advTab !== "svc");
  $("subProg").classList.toggle("active", advTab === "prog");
  $("subSvc").classList.toggle("active", advTab === "svc");
  if (advTab === "svc") refreshSvcs();
}

function setView(v) {
  view = v;
  $("viewEasy").classList.toggle("hidden", v !== "easy");
  $("viewAdv").classList.toggle("hidden", v !== "adv");
  $("viewLore").classList.toggle("hidden", v !== "lore");
  $("viewHelp").classList.toggle("hidden", v !== "help");
  $("tabEasy").classList.toggle("active", v === "easy");
  $("tabAdv").classList.toggle("active", v === "adv");
  $("tabLore").classList.toggle("active", v === "lore");
  $("tabHelp").classList.toggle("active", v === "help");
  if (v === "adv") { refreshRows(); refreshSvcs(); }
  if (v === "lore") renderLore();
  if (v === "help") renderHelp();
}

// ---------------------------------------------------------------- LORE
const LORE = {
  it: {
    hero: "lore/hero.webp",
    title: "Gli Einherjar",
    sub: "Coloro che ogni sera cadono, e ogni mattina risorgono.",
    pages: [
      { img: "lore/01_choosing.webp", title: "I prescelti",
        text: "Einherjar, in norreno antico: einn («uno», «solo») e herr («esercito»): «coloro che combattono da soli», o «l'esercito di uno». Sono i guerrieri caduti in battaglia che Odino sceglie per sé. Nella Grímnismál è Odino stesso a dirlo: ogni giorno sceglie i caduti e li manda a Valhalla; metà dei morti va a Valhalla, l'altra metà a Fólkvangr, il campo di Freyja. A portarli via dal campo scendono le valchirie, «colei che sceglie i morti»: le vedi nell'illustrazione, sopra il fumo e gli scudi spezzati, con Odino alle spalle." },
      { img: "lore/02_valhalla.webp", title: "La sala dei caduti",
        text: "A Valhalla gli einherjar vivono una giornata che si ripete identica. Ogni mattina indossano l'armatura, escono nel cortile e si battono gli uni contro gli altri finché cadono. Alla sera risorgono tutti interi, e comincia il banchetto: Andhrímnir cuoce ogni notte il cinghiale Sæhrímnir, che rinasce ogni mattina; la capra Heiðrún, appoggiata al muro della sala, versa idromele dai suoi corni, e le valchirie servono da bere. Il soffitto è fitto di scudi dorati, come nella seconda tavola." },
      { img: "lore/03_dawn.webp", title: "Alba e Ragnarök",
        text: "Valhalla ha 540 porte, e da ognuna usciranno 800 einherjar il giorno in cui squillerà il Gjallarhorn: marceranno con Odino sul campo di Vígríðr, contro il lupo Fenrir e i giganti. Ma il loro ufficio quotidiano è un altro, e più quieto: dimostrare che cadere e rialzarsi è un ciclo, non una sconfitta. È per questo che il programma porta il loro nome." }
    ],
    closing: "E adesso guarda cosa fa Einherjar sul tuo PC: ogni sera tu premi «Kill 'em All» e i processi inutili cadono; ogni mattina il «Ripristino» li chiama di nuovo in piedi, e il banchetto ricomincia. L'applicazione fa ai processi quello che gli einherjar fanno a Valhalla: li manda a terra, e li fa risorgere.",
    sources: "Fonti: Grímnismál 18–19, 23 · Vafþrúðnismál 51 · Gylfaginning 20–21, 36–41 (Edda poetica e Edda in prosa). Illustrazioni generate in locale con FLUX.2 Klein."
  },
  en: {
    hero: "lore/hero.webp",
    title: "The Einherjar",
    sub: "Those who fall every evening, and rise again every morning.",
    pages: [
      { img: "lore/01_choosing.webp", title: "The chosen",
        text: "Einherjar, in Old Norse: einn (‘one’, ‘alone’) and herr (‘army’): ‘those who fight alone’, or ‘the army of one’. They are the warriors fallen in battle whom Odin chooses for himself. In Grímnismál Odin says it himself: every day he chooses the slain and sends them to Valhalla; half of the dead go to Valhalla, the other half to Fólkvangr, Freyja’s field. The valkyries — ‘she who chooses the slain’ — come down to the battlefield to carry them away: you can see them in the illustration, above the smoke and broken shields, with Odin behind." },
      { img: "lore/02_valhalla.webp", title: "The hall of the slain",
        text: "In Valhalla the einherjar live one identical day, over and over. Every morning they put on their armour, walk into the courtyard and fight each other until they fall. Every evening they rise whole again and the feast begins: Andhrímnir cooks the boar Sæhrímnir each night, and it is reborn each morning; the goat Heiðrún, standing by the wall of the hall, pours mead from her horns, and the valkyries serve the drink. The rafters are covered with golden shields, as in the second plate." },
      { img: "lore/03_dawn.webp", title: "Dawn and Ragnarök",
        text: "Valhalla has 540 doors, and out of each will come 800 einherjar on the day the Gjallarhorn sounds: they will march with Odin onto the field of Vígríðr, against the wolf Fenrir and the giants. But their daily office is another one, and quieter: to show that falling and rising again is a cycle, not a defeat. That is why this program carries their name." }
    ],
    closing: "Now look at what Einherjar does on your PC: every evening you press ‘Kill ’em All’ and the useless processes fall; every morning ‘Restore’ calls them back to their feet, and the feast begins again. The app does to processes what the einherjar do in Valhalla: it lays them down, and makes them rise again.",
    sources: "Sources: Grímnismál 18–19, 23 · Vafþrúðnismál 51 · Gylfaginning 20–21, 36–41 (Poetic Edda and Prose Edda). Illustrations generated locally with FLUX.2 Klein."
  }
};

function renderLore() {
  const L = LORE[lang] || LORE.it;
  const pages = L.pages.map(p => `
    <article class="lore-page">
      <img src="${p.img}" alt="" />
      <div class="lore-txt">
        <h3>${p.title}</h3>
        <p>${p.text}</p>
      </div>
    </article>`).join("");
  $("loreBody").innerHTML = `
    <div class="lore-hero">
      <img src="${L.hero || L.pages[0].img}" alt="" />
      <div class="lore-hero-txt">
        <h2>${L.title}</h2>
        <p>${L.sub}</p>
      </div>
    </div>
    ${pages}
    <div class="lore-closing">${L.closing}</div>
    <div class="lore-sources">${L.sources}</div>`;
}


// ---------------------------------------------------------------- MANUALE
const HELP = {
  it: [
    { t: "Cos'è Einherjar", h: `<p>App portatile che prima di giocare chiude processi e servizi che non servono e li rimette a posto dopo: come gli <i>einherjar</i>, che a Valhalla cadono ogni sera e risorgono ogni mattina. Tre pulsanti: <b>Kill 'em All</b> (gaming), <b>Bench</b>, <b>Ripristino</b>.</p><p>Senza amministratore si chiudono le app ma <b>non</b> i servizi di Windows: il badge in alto lo dice e il pulsante <b>Riavvia come amministratore</b> rilancia l'app con l'UAC. Al primo avvio parte l'<b>onboarding</b> (obbligatorio: scelta o salto esplicito); per rivederlo: Advanced → <b>Ripercorri onboarding</b>.</p>` },
    { t: "Easy — i tre pulsanti", h: `<table class="helptbl">
      <tr><td><b>Kill 'em All</b></td><td>chiude app e servizi non necessari (browser, telemetria, stampa, update, VM), spegne Docker Desktop e WSL con attesa, chiude Hermes se «Tieni Hermes» è off. Salva tutto in <code>state.json</code>.</td></tr>
      <tr><td><b>Bench 'em All</b></td><td>come Kill 'em All, <b>più</b> i programmi marcati <b>Bench</b>: gli strumenti di misura integrati (Aquasuite, HWiNFO64, Afterburner + RTSS, PresentMon, overlay/servizi NV display, GameInput) e quelli che marchi tu dalla colonna Regola di Advanced. Per benchmark puliti.</td></tr>
      <tr><td><b>Ripristino</b></td><td>rilegge <code>state.json</code>, riavvia i servizi fermati e riapre le app chiuse (con il token utente), poi Docker Desktop e Hermes. WSL resta spento. Card bordata d'oro = ripristino in sospeso (con data).</td></tr>
      <tr><td><b>Dry run</b></td><td>non chiude nulla: scrive solo il piano nel log.</td></tr></table>` },
    { t: "Azioni rapide — i chip (Easy)", h: `<p>Sono le <b>Azioni rapide</b> (in Advanced trovi gli stessi 5 interruttori di base nel pannello <b>Azioni rapide</b>). Ogni chip risponde a una domanda sola: <b>in gaming lo tengo aperto o lo chiudo?</b> Acceso = <b>Tieni aperto X</b>; spento = <b>Chiudi X</b>. Lo stato vive in <code>config.json</code> (ON → <code>extra_keep</code> / flag di keep, OFF → <code>extra_kill</code>).</p><table class="helptbl">
      <tr><th>All'avvio</th><th>Stato</th><th>Effetto</th></tr>
      <tr><td>Tieni aperto NVIDIA Overlay</td><td><b>acceso</b></td><td>non chiude l'overlay NVIDIA (serve a ShadowPlay)</td></tr>
      <tr><td>Chiudi Hermes</td><td>spento</td><td>chiude Hermes gateway + desktop</td></tr>
      <tr><td>Chiudi Edge</td><td>spento</td><td>chiude Microsoft Edge</td></tr>
      <tr><td>Tieni aperto Steam</td><td><b>acceso</b></td><td>non chiude Steam (di default restano anche Steam Web Helper e Ubisoft Connect)</td></tr>
      <tr><td>Chiudi Apollo/Sunshine</td><td>spento</td><td>ferma Apollo/Sunshine e chiude <code>encoderserver</code></td></tr></table>
      <p>I 5 interruttori base compaiono <b>solo se quel software è installato</b> su quel PC (un flag cambiato dal default resta visibile). <b>Chip utente</b>: clic = passa da «Tieni aperto» a «Chiudi» e viceversa, <b>✕</b> = toglie interruttore e regola. <b>+ aggiungi</b>: nome processo (autocompletamento) + Chiudi / Tieni aperto → diventa un chip. Le regole create da Advanced senza promuoverle compaiono come chip <code>Tieni aperto X</code> / <code>Chiudi X</code> con ✕.</p>` },
    { t: "Advanced — tabella e regole", h: `<p>Le due linguette <b>Programmi</b> (pannello Azioni rapide con 5 interruttori Mjolnir, ricerca, contatori, tabella processi con regole) e <b>Servizi</b> (tabella servizi) (Nome, Classe, Proc, MB, Percorso, Regola). La classe si vede nella colonna <b>Classe</b> (passa il mouse sul badge per il suggerimento).</p><table class="helptbl">
      <tr><th>Classe</th><th>Cosa vuol dire</th></tr>
      <tr><td>Chiudi</td><td>in lista nera o in <code>extra_kill</code>: viene chiuso da Kill 'em All</td></tr>
      <tr><td>Condizionale</td><td>dipende da un'azione rapida: Edge, Overlay NVIDIA, Steam, Apollo/Sunshine. In tabella <b>non</b> compare la parola «Condizionale»: compare lo stato attuale, <b>Tieni aperto</b> o <b>Chiudi</b>, deciso dai chip</td></tr>
      <tr><td>Tieni aperto</td><td>protetto: in <code>extra_keep</code>, nella deny-list di sistema o fra i nomi noti (svchost, explorer, dwm…). Non viene toccato</td></tr>
      <tr><td>Gestito</td><td>lo chiude una fase dedicata del motore — albero Hermes (hermes, node, python, uv…), Docker Desktop, WSL, script — e <b>non</b> viene riaperto dal Ripristino</td></tr>
      <tr><td>Chiudi per Bench</td><td>marcato Bench: strumenti di misura integrati (Aquasuite, HWiNFO64, Afterburner/RTSS, PresentMon, GameInput) <b>oppure</b> scelti da te con il pulsante <code>Bench</code> in Regola. Resta in Kill 'em All, si chiude solo in Bench 'em All; lo riapre il Ripristino</td></tr>
      <tr><td>Nuovo</td><td>sconosciuto a Einherjar: non viene toccato finché non gli dai una regola (Chiudi / Tieni aperto) o lo promuovi a chip</td></tr></table>
      <p><b>Gestito ≠ Condizionale.</b> Il <b>condizionale</b> decide con te: se l'interruttore dice «Tieni aperto» resta, altrimenti si chiude. Il <b>gestito</b> invece si chiude con una procedura del motore (kill dell'albero di processo, spegnimento Docker/WSL) e il Ripristino non lo riapre da solo: o lo riavvii tu, o riparte alla riaccensione.</p>
      <p><b>Colonna Regola</b>: in ogni riga trovi <code>Chiudi</code> (nome in <code>extra_kill</code>), <code>Tieni aperto</code> (in <code>extra_keep</code>), <code>Bench</code> (in <code>extra_bench</code>: si chiude <b>solo</b> con Bench 'em All) e il cerchio <b>↺</b> che toglie ogni regola e torna al default. La regola attiva è evidenziata in oro (Bench in azzurro), il cerchio si accende quando c'è una regola da togliere.</p>
      <p><b>Scansione dei processi</b>: non c'è un pulsante "rescan" separato perché l'inventario si rifà da solo — all'avvio dell'app e <b>ogni volta che apri Advanced</b> (più il pulsante <b>Aggiorna</b>) Einherjar rilegge i processi in esecuzione e li classifica. Se trova processi che non conosce (classe <b>Nuovo</b>) compare un <b>pallino</b> sul tab Advanced e il messaggio in basso «N nuovi programmi sconosciuti — vedi Advanced»; l'onboarding («Ripercorri onboarding») te li ripropone da scegliere.</p>
      <p><b>Caselle Mjolnir</b> (pannello Azioni rapide): il martello è <b>alto</b> quando l'azione è spenta, <b>abbassato</b> (con bagliore) quando è attiva. Passa il mouse su pulsanti, chip, classi e caselle per un suggerimento in una riga.</p>
      <p><b>Filtri e ordinamento</b>: in <b>Programmi</b> il menu a tendina filtra per classe (Chiudi / Tieni aperto / Condizionale / Chiudi per Bench / Gestito / Nuovo) e si ordina cliccando le intestazioni Nome · Classe · Proc · RAM (MB) · Percorso (un secondo clic inverte; la freccia dorata indica la colonna attiva). La colonna <b>RAM (MB)</b> è la memoria totale usata dai processi con quel nome. In <b>Servizi</b> il filtro sceglie Tutti / in esecuzione / Da fermare / tenuti attivi / fermo / Solo Bench e le intestazioni Servizio · Stato · PID · RAM (MB) · Descrizione · Regola ordinano allo stesso modo.</p>
      <p><b>Due linguette — Programmi · Servizi</b>: <b>Programmi</b> è la tabella dei processi (con Azioni rapide e regole); <b>Servizi</b> è la tabella dei servizi di Windows che Kill 'em All fermerebbe, con le stesse colonne nell'ordine dei Programmi: Servizio · Stato · PID · RAM (MB) · Descrizione · Regola (RAM e PID sono del processo che ospita il servizio, «—» se fermo). Nella colonna Regola: <code>Ferma</code> = verrà fermato (default), <code>Tieni attivo</code> = escluso (salvato in <code>extra_keep_svc</code>), cerchio <b>↺</b> = torna al default. Il contatore in alto («servizi da fermare: N · K tenuti attivi») conta solo quelli accesi e non tenuti. Nessuna azione preliminare: liste integrate + preset (programmi tipo Teams, Skype, Cortana, OneDrive; servizi tipo SysMain, Fax, WpnService…) marcano già tutto.</p>
      <p><b>Ripercorri onboarding</b> riapre la scelta dei programmi in evidenza.</p>` },
    { t: "CLI (lo stesso exe, scriptabile)", h: `<pre>einherjar.exe gaming  [--dry-run] [--json] [--keep-hermes] [--keep-edge]
                      [--kill-steam] [--keep-streaming] [--no-keep-overlay]
einherjar.exe bench   [stesse opzioni]
einherjar.exe restore [--dry-run] [--json]
einherjar.exe audit   [--json]      (alias: classify)
einherjar.exe status                (stato in JSON)
einherjar.exe svc &lt;nome&gt; [state|start|stop]
einherjar.exe --selftest [--print]
einherjar.exe --version</pre>
      <p><code>--dry-run</code> = piano senza effetti; <code>--json</code> = output JSON per script. I flag CLI valgono solo per quella esecuzione: la configurazione permanente è in <code>config.json</code>. Un sottocomando sconosciuto apre la GUI (non dà errore).</p>` },
    { t: "config.json — tutti i campi", h: `<p>Percorso: <code>%APPDATA%\\Einherjar\\config.json</code> (i campi mancanti prendono il default). Esempio:</p>
      <pre>{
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
}</pre>
      <table class="helptbl">
      <tr><th>Campo</th><th>Default</th><th>Cosa fa</th></tr>
      <tr><td><code>lang</code></td><td>"it"</td><td>lingua: <code>"it"</code> o <code>"en"</code></td></tr>
      <tr><td><code>flags.keep_overlay</code></td><td>true</td><td>tieni aperto NVIDIA Overlay (ShadowPlay)</td></tr>
      <tr><td><code>flags.keep_hermes</code></td><td>false</td><td>tieni aperto Hermes gateway + desktop</td></tr>
      <tr><td><code>flags.keep_edge</code></td><td>false</td><td>tieni aperto Edge</td></tr>
      <tr><td><code>flags.kill_steam</code></td><td>false</td><td>chiudi anche Steam (invertito: true = chiudi)</td></tr>
      <tr><td><code>flags.keep_streaming</code></td><td>false</td><td>tieni aperto Apollo/Sunshine</td></tr>
      <tr><td><code>extra_kill</code></td><td>[]</td><td>nomi di processo da chiudere sempre (classe <code>chiudi</code>)</td></tr>
      <tr><td><code>extra_keep</code></td><td>[]</td><td>nomi da non toccare <b>mai</b>: ha precedenza su <code>extra_kill</code> e sulla lista nera</td></tr>
      <tr><td><code>chips</code></td><td>[]</td><td>interruttori in evidenza in Easy: <code>{name, action}</code>, action <code>"kill"</code> = chiudi, <code>"keep"</code> = tieni. L'on/off è in <code>extra_kill</code>/<code>extra_keep</code></td></tr>
      <tr><td><code>onboarded</code></td><td>false</td><td><code>false</code> → l'onboarding ricompare al prossimo avvio</td></tr>
      </table>
      <p>Nomi: <b>minuscolo, senza <code>.exe</code></b> (es. <code>obs64</code>, <code>spotify</code>, <code>nvidia overlay</code>, <code>msedge</code>); confronto esatto. La lista nera di sistema e la protezione dei servizi critici sono compilate nel programma e non si modificano dal config.</p>` },
    { t: "Aggiornamenti", h: `<p>All'avvio Einherjar interroga GitHub (release <code>kiwivda/einherjar</code>). Se c'è una versione più nuova il numero di versione in basso a destra guadagna un <b>pallino dorato</b>; cliccandolo si apre il popup <b>Aggiornamenti</b> con versione attuale, ultima release e note.</p>
      <ul><li><b>Aggiorna e riavvia</b>: scarica <code>einherjar.exe</code> dalla release, lo sostituisce a processo chiuso (lo script attende l'uscita, copia e riavvia) e lascia l'exe precedente come <code>einherjar.exe.old</code>. L'exe viene scaricato in <code>%LOCALAPPDATA%\\Einherjar\\updates\\</code>, log in <code>apply.log</code>.</li>
      <li><b>Impostazioni</b>: <code>config.json</code> e <code>state.json</code> stanno in <code>%APPDATA%\\Einherjar</code>, fuori dall'exe: l'aggiornamento non li tocca. I campi nuovi mancanti prendono il default.</li>
      <li><b>Se la cartella dell'exe non è scrivibile</b> (es. Program Files) l'app lo dice e propone di scaricare a mano dalla pagina GitHub.</li>
      <li>Da riga di comando: <code>einherjar.exe check-update</code> stampa il JSON del controllo.</li></ul>` },
    { t: "state.json e log", h: `<ul>
      <li><code>%APPDATA%\\Einherjar\\state.json</code> — ripristino in sospeso: <code>active</code>, <code>since</code>, <code>updated</code>, <code>services[]</code>, <code>apps[{name, path, cmd}]</code>, <code>docker</code>, <code>wsl</code>, <code>hermes</code>, <code>bench</code>. Serve perché due run di fila o un run interrotto non facciano perdere i servizi fermi del primo.</li>
      <li><code>%LOCALAPPDATA%\\Einherjar\\logs\\</code> — <code>run-*.jsonl</code> / <code>dryrun-*.jsonl</code> (un JSON per riga: <code>header</code>, <code>docker</code>, <code>wsl</code>, <code>hermes</code>, <code>kill</code>, <code>skip-deny</code>, <code>skip-self</code>, <code>svc</code>, <code>svc-fail</code>, <code>summary</code>), <code>restore-*.jsonl</code> (esito ripristino), <code>selftest.json</code>.</li></ul>` },
    { t: "Sicurezza e problemi comuni", h: `<ul>
      <li>Einherjar non tocca <b>sé stesso</b> (antenati e WebView2 della propria finestra: <code>skip-self</code> nel log).</li>
      <li>Servizi critici (RPC, DCOM, event log, WMI, audio, plug and play…) protetti da regex compilate; <code>spacedesk</code> è in deny-list.</li>
      <li>Il Ripristino lancia le app con il <b>token utente</b> (via explorer), non elevate.</li>
      <li>Servizi non fermati (<code>svc-skip</code> / <code>svc-fail</code>) = manca l'amministratore → «Riavvia come amministratore».</li>
      <li><b>Apollo / Sunshine</b> che non si chiude: l'host è <code>sunshine.exe</code> + <code>sunshinesvc.exe</code> (servizio <code>ApolloService</code>). Gira come SYSTEM, quindi serve l'amministratore; con «Tieni Apollo/Sunshine» spento Einherjar ora li chiude tutti e tre (log <code>kill</code> / <code>svc</code>).</li>
      <li><code>kill-fail</code> nel log: il processo non si è lasciato chiudere (di solito di SYSTEM senza amministratore).</li>
      <li><b>What it does</b>: both tables (Programs and Services) have a column with a plain-language explanation of each item — built-in descriptions for known programs/services, otherwise the description from the exe&rsquo;s own version info (or the Windows service name). Hover the cell for the full text; search also matches the description. The <code>?</code> panel shows it too.</li>
      <li><b>Streaming Guard</b> (Azioni rapide, acceso di default): se un client è collegato ad Apollo/Sunshine (porte 47984–48010 con connessione attiva) il host di streaming e il suo servizio non vengono mai chiusi. In Bench il riepilogo confronta RAM/VRAM libera dopo, processi chiusi e tempo con la corsa Bench precedente (<code>einherjar.exe history</code>).</li>
      <li><b>Anteprima e conferma</b>: Kill/Bench aprono prima un'anteprima con caselle; le voci senza spunta restano attive solo per quella corsa (<code>--exclude a,b</code> da CLI). Il <code>?</code> accanto alla classe spiega il perché; in alto il badge mostra Pronto / Gaming / Bench / Ripristino parziale; <code>Esc</code> chiude le finestre; testo minimo 12 px.</li>
      <li><b>Identità verificata</b>: prima di chiudere, Einherjar ricontrolla creation time ed eseguibile sullo stesso handle con cui termina; un PID riusato viene segnalato come <code>target-changed</code> e lasciato stare.</li>
      <li><b>Stop servizi con motivo</b>: esiti SCM nel log (<code>stopped</code>, <code>already-stopped</code>, <code>access-denied</code>, <code>cannot-stop</code>, <code>stop-timeout</code>, <code>dependent-running</code>…); command line spenta di default, mascherata se attivata, log ruotati dopo 30 giorni / 10 MB.</li>
      <li><b>Aggiornamenti firmati</b>: ogni release è firmata con minisign; l'app verifica la firma prima di installare e torna all'exe precedente se il nuovo non parte. <code>einherjar.exe verify file.exe</code> per il controllo a mano.</li>
      <li><b>Stato atomico e lock</b>: <code>state.json</code> viene scritto dopo ogni azione (con copia .bak); un lock impedisce due esecuzioni/ripristini insieme (GUI + CLI); un ripristino incompleto resta in sospeso con le sole voci mancanti.</li>
      <li><b>Processi protetti</b>: i processi di sistema e critici (system, smss, csrss, winlogon, services, lsass, svchost, dwm, einherjar…) non vengono mai toccati, nemmeno se scritti in una regola o in <code>extra_kill</code>; vengono ripuliti dalla configurazione.</li>
      <li><b>«Tieni aperto» vince</b> anche su Bench: un programma tenuto aperto non viene chiuso nemmeno da Bench 'em All.</li>
      <li><code>fdPHost</code>, <code>RmSvc</code> restano fermati/lì per dipendenze attive: innocuo, capita anche con lo script PowerShell.</li>
      <li>Restano ~230 processi invece di ~100? ~150 sono di sistema (sessione 0) e non si toccano; Hermes tenuto aggiunge ~45 processi.</li>
      <li>Overlay NVIDIA assente? «Tieni NVIDIA Overlay» deve essere on. Se un'app non torna, guarda <code>restore-*.jsonl</code>.</li>
      <li>Per provare senza rischi: spunta <b>Dry run</b> e leggi il riepilogo.</li></ul>` },
  ],
  en: [
    { t: "What Einherjar is", h: `<p>Portable app that closes unneeded processes and services before gaming and puts them back afterwards — like the <i>einherjar</i> who fall every evening in Valhalla and rise again every morning. Three buttons: <b>Kill 'em All</b>, <b>Bench</b>, <b>Restore</b>.</p><p>Without administrator rights apps close but <b>not</b> Windows services: the badge says so and <b>Restart as administrator</b> relaunches the app through UAC. First run: blocking <b>onboarding</b> (pick or explicitly skip). To see it again: Advanced → <b>Re-run onboarding</b>.</p>` },
    { t: "Easy — the three buttons", h: `<table class="helptbl">
      <tr><td><b>Kill 'em All</b></td><td>closes unneeded apps and services (browsers, telemetry, printing, updates, VMs), shuts down Docker Desktop and WSL with a wait, closes Hermes unless "Keep Hermes" is on. Saves everything to <code>state.json</code>.</td></tr>
      <tr><td><b>Bench 'em All</b></td><td>like Kill 'em All, <b>plus</b> the programs marked <b>Bench</b>: the built-in measuring tools (Aquasuite, HWiNFO64, Afterburner + RTSS, PresentMon, NV display overlay/services, GameInput) and the ones you mark from the Rule column in Advanced. For clean benchmarks.</td></tr>
      <tr><td><b>Restore</b></td><td>re-reads <code>state.json</code>, restarts stopped services and reopens closed apps (as the user, not elevated), then Docker Desktop and Hermes. WSL stays off. Gold-bordered card = pending restore (with date).</td></tr>
      <tr><td><b>Dry run</b></td><td>changes nothing: only logs the plan.</td></tr></table>` },
    { t: "Quick actions — the chips (Easy)", h: `<p>These are the <b>Quick actions</b> (Advanced shows the same 5 base switches in the <b>Quick actions</b> panel). Every chip answers one question: <b>while gaming, do I keep it open or close it?</b> ON = <b>Keep open X</b>; OFF = <b>Close X</b>. State lives in <code>config.json</code> (ON → <code>extra_keep</code> / keep flags, OFF → <code>extra_kill</code>).</p>
      <table class="helptbl">
      <tr><th>At startup</th><th>State</th><th>Effect</th></tr>
      <tr><td>Keep open NVIDIA Overlay</td><td><b>on</b></td><td>does not close the NVIDIA overlay (ShadowPlay)</td></tr>
      <tr><td>Close Hermes</td><td>off</td><td>closes Hermes gateway + desktop</td></tr>
      <tr><td>Close Edge</td><td>off</td><td>closes Microsoft Edge</td></tr>
      <tr><td>Keep open Steam</td><td><b>on</b></td><td>does not close Steam (by default Steam Web Helper and Ubisoft Connect stay too)</td></tr>
      <tr><td>Close Apollo/Sunshine</td><td>off</td><td>stops Apollo/Sunshine and closes <code>encoderserver</code></td></tr></table>
      <p>The 5 base switches only appear <b>if that software is installed</b> on this PC (a flag changed from its default stays visible). <b>User chips</b>: click toggles Keep open ↔ Close, <b>✕</b> removes switch and rule. <b>+ add</b>: process name (autocomplete) + Close / Keep open → becomes a chip.</p>` },
    { t: "Advanced — table and rules", h: `<p>The two tabs <b>Programs</b> (Quick actions panel with 5 Mjolnir switches, search, counters, process table with rules) and <b>Services</b> (service table) (Name, Class, Count, MB, Path, Rule). The class is in the <b>Class</b> column (hover the badge for a hint).</p>
      <table class="helptbl">
      <tr><th>Class</th><th>Meaning</th></tr>
      <tr><td>Close</td><td>on the blacklist or in <code>extra_kill</code>: closed by Kill 'em All</td></tr>
      <tr><td>Conditional</td><td>depends on a quick action: Edge, NVIDIA Overlay, Steam, Apollo/Sunshine. In the table the word “Conditional” is <b>not</b> shown: you see the current state, <b>Keep open</b> or <b>Close</b>, set by the chips</td></tr>
      <tr><td>Keep open</td><td>protected: in <code>extra_keep</code>, system deny-list or known names (svchost, explorer, dwm…). Never touched</td></tr>
      <tr><td>Managed</td><td>closed by a dedicated engine phase — Hermes tree (hermes, node, python, uv…), Docker Desktop, WSL, scripts — and <b>not</b> reopened by Restore</td></tr>
      <tr><td>Close for Bench</td><td>marked Bench: built-in measuring tools (Aquasuite, HWiNFO64, Afterburner/RTSS, PresentMon, GameInput) <b>or</b> ones you pick with the <code>Bench</code> button in Rule. Stays during Kill 'em All, closed only in Bench 'em All; Restore reopens it</td></tr>
      <tr><td>New</td><td>unknown to Einherjar: untouched until you give it a rule (Close / Keep open) or promote it to a chip</td></tr></table>
      <p><b>Managed ≠ Conditional.</b> A <b>conditional</b> app is decided with you: if the switch says “Keep open” it stays, otherwise it closes. A <b>managed</b> one is closed by an engine procedure (process-tree kill, Docker/WSL shutdown) and Restore does not reopen it by itself.</p>
      <p><b>Rule column</b>: each row has <code>Close</code> (name into <code>extra_kill</code>), <code>Keep open</code> (into <code>extra_keep</code>), <code>Bench</code> (into <code>extra_bench</code>: closed by Bench 'em All <b>only</b>) and the <b>↺</b> circle that removes any rule and goes back to default. The active rule is highlighted in gold (Bench in light blue); the circle lights up when there is a rule to remove.</p>
      <p><b>Process scan</b>: there is no separate "rescan" button because the inventory refreshes itself — on app start and <b>every time you open Advanced</b> (plus the <b>Refresh</b> button) Einherjar re-reads the running processes and classifies them. Unknown processes (<b>New</b> class) put a <b>dot</b> on the Advanced tab and the message «N unknown new programs — see Advanced» at the bottom; «Re-run onboarding» offers them again.</p>
      <p><b>Mjolnir checkboxes</b> (Quick actions panel): the hammer is <b>up</b> when the action is off, <b>slammed down</b> (with a glow) when it is on. Hover buttons, chips, classes and checkboxes for a one-line hint.</p>
      <p><b>Filters and sorting</b>: in <b>Programs</b> the drop-down filters by class (Close / Keep open / Conditional / Close for Bench / Managed / New) and clicking Name · Class · Proc · RAM (MB) · Path sorts the table (second click reverses; the gold arrow marks the active column). The <b>RAM (MB)</b> column is the total memory used by processes with that name. In <b>Services</b> the filter picks All / running / To stop / kept running / stopped / Bench only, and the Service · State · PID · RAM (MB) · Description · Rule headers sort the same way.</p>
      <p><b>Two tabs — Programs · Services</b>: <b>Programs</b> is the process table (with Quick actions and rules); <b>Services</b> is the table of Windows services Kill 'em All would stop, with the same columns in the Programs order: Service · State · PID · RAM (MB) · Description · Rule (RAM and PID belong to the process hosting the service, «—» when stopped). Rule column: <code>Stop</code> = will be stopped (default), <code>Keep running</code> = excluded (saved in <code>extra_keep_svc</code>), <b>↺</b> circle = back to default. The counter on top («services to stop: N · K kept running») counts running, non-kept ones. No preliminary work: built-in lists + preset (programs like Teams, Skype, Cortana, OneDrive; services like SysMain, Fax, WpnService…) already mark everything.</p>
      <p><b>Re-run onboarding</b> reopens the highlighted-programs chooser.</p>` },
    { t: "CLI (same exe)", h: `<pre>einherjar.exe gaming  [--dry-run] [--json] [--keep-hermes] [--keep-edge]
                      [--kill-steam] [--keep-streaming] [--no-keep-overlay]
einherjar.exe bench   [same options]
einherjar.exe restore [--dry-run] [--json]
einherjar.exe audit   [--json]      (alias: classify)
einherjar.exe status                (JSON system state)
einherjar.exe svc &lt;name&gt; [state|start|stop]
einherjar.exe --selftest [--print]
einherjar.exe --version</pre>
      <p><code>--dry-run</code> = plan only; <code>--json</code> = machine readable. CLI flags apply to that run only: permanent settings live in <code>config.json</code>. Unknown subcommands open the GUI (no error).</p>` },
    { t: "config.json — every field", h: `<p>Path: <code>%APPDATA%\\Einherjar\\config.json</code> (missing fields fall back to defaults). Example:</p>
      <pre>{
  "lang": "en",
  "flags": { "keep_overlay": true, "keep_hermes": false, "keep_edge": false, "kill_steam": false, "keep_streaming": false },
  "extra_kill": ["obs64"],
  "extra_keep": ["notepad"],
  "chips": [ { "name": "obs64", "action": "kill" }, { "name": "notepad", "action": "keep" } ],
  "onboarded": true
}</pre>
      <table class="helptbl">
      <tr><th>Field</th><th>Default</th><th>Meaning</th></tr>
      <tr><td><code>lang</code></td><td>"it"</td><td>language: <code>"it"</code> or <code>"en"</code></td></tr>
      <tr><td><code>flags.keep_overlay</code></td><td>true</td><td>keep NVIDIA Overlay open (ShadowPlay)</td></tr>
      <tr><td><code>flags.keep_hermes</code></td><td>false</td><td>keep Hermes gateway + desktop open</td></tr>
      <tr><td><code>flags.keep_edge</code></td><td>false</td><td>keep Edge open</td></tr>
      <tr><td><code>flags.kill_steam</code></td><td>false</td><td>close Steam too (inverted: true = close)</td></tr>
      <tr><td><code>flags.keep_streaming</code></td><td>false</td><td>keep Apollo/Sunshine open</td></tr>
      <tr><td><code>extra_kill</code></td><td>[]</td><td>process names always closed</td></tr>
      <tr><td><code>extra_keep</code></td><td>[]</td><td>process names never touched: wins over <code>extra_kill</code> and the blacklist</td></tr>
      <tr><td><code>chips</code></td><td>[]</td><td>switches shown in Easy: <code>{name, action}</code>, <code>"kill"</code> or <code>"keep"</code>. On/off lives in <code>extra_kill</code>/<code>extra_keep</code></td></tr>
      <tr><td><code>onboarded</code></td><td>false</td><td><code>false</code> → onboarding shows again next start</td></tr>
      </table>
      <p>Names: <b>lowercase, no <code>.exe</code></b> (e.g. <code>obs64</code>, <code>spotify</code>, <code>nvidia overlay</code>); exact match. The system blacklist and the critical-service protection are compiled in and cannot be changed from config.</p>` },
    { t: "Updates", h: `<p>On startup Einherjar asks GitHub (release <code>kiwivda/einherjar</code>). If a newer version exists the version number in the bottom-right gets a <b>gold dot</b>; clicking it opens the <b>Updates</b> popup with current version, latest release and notes.</p>
      <ul><li><b>Update and restart</b>: downloads <code>einherjar.exe</code> from the release, swaps it once the process has exited (a script waits, copies and restarts) and keeps the old exe as <code>einherjar.exe.old</code>. Download goes to <code>%LOCALAPPDATA%\\Einherjar\\updates\\</code>, log in <code>apply.log</code>.</li>
      <li><b>Settings</b>: <code>config.json</code> and <code>state.json</code> live in <code>%APPDATA%\\Einherjar</code>, outside the exe: the update does not touch them. New missing fields take defaults.</li>
      <li><b>If the exe folder is not writable</b> (e.g. Program Files) the app says so and suggests downloading by hand from the GitHub page.</li>
      <li>From the command line: <code>einherjar.exe check-update</code> prints the check as JSON.</li></ul>` },
    { t: "state.json and logs", h: `<ul>
      <li><code>%APPDATA%\\Einherjar\\state.json</code> — pending restore: <code>active</code>, <code>since</code>, <code>updated</code>, <code>services[]</code>, <code>apps[]</code>, <code>docker</code>, <code>wsl</code>, <code>hermes</code>, <code>bench</code>.</li>
      <li><code>%LOCALAPPDATA%\\Einherjar\\logs\\</code> — <code>run-*.jsonl</code>, <code>dryrun-*.jsonl</code>, <code>restore-*.jsonl</code>, <code>selftest.json</code>.</li></ul>` },
    { t: "Safety and common issues", h: `<ul>
      <li>Einherjar never touches itself (ancestors and its own WebView2: <code>skip-self</code>).</li>
      <li>Critical services protected by compiled regexes; <code>spacedesk</code> is denied.</li>
      <li>Restore launches apps as the regular user (via explorer).</li>
      <li>Services not stopped (<code>svc-skip</code> / <code>svc-fail</code>) = missing administrator → «Restart as administrator».</li>
      <li><b>Apollo / Sunshine</b> not closing: the host is <code>sunshine.exe</code> + <code>sunshinesvc.exe</code> (service <code>ApolloService</code>). It runs as SYSTEM, so it needs administrator; with «Keep Apollo/Sunshine» off Einherjar now kills all three (log <code>kill</code> / <code>svc</code>).</li>
      <li><code>kill-fail</code> in the log: the process refused to close (usually SYSTEM-owned without administrator).</li>
      <li><b>Cosa fa</b>: nelle due tabelle (Programmi e Servizi) una colonna spiega in parole semplici ogni voce — descrizioni integrate per i programmi/servizi noti, altrimenti quella delle risorse di versione dell'exe (o il nome del servizio di Windows). Passa il mouse sulla cella per il testo intero; la ricerca guarda anche la descrizione. C'è anche nel pannello <code>?</code>.</li>
      <li><b>Streaming Guard</b> (Quick actions, on by default): if a streaming client is connected to Apollo/Sunshine (ports 47984–48010 with an established connection), the streaming host and its service are never closed. In Bench the summary compares RAM/VRAM free after, closed processes and time with the previous Bench run (<code>einherjar.exe history</code>).</li>
      <li><b>Preview &amp; confirmation</b>: Kill/Bench first open a preview with tick boxes; unticked items stay open for that run only (<code>--exclude a,b</code> in CLI). <code>? </code> next to a class explains why; the top badge shows Ready / Gaming / Bench / Partial restore; <code>Esc</code> closes dialogs; on-screen text is at least 12 px.</li>
      <li><b>Verified identity</b>: before closing, Einherjar re-checks creation time and executable on the same handle it terminates; a reused PID is reported as <code>target-changed</code> and left alone.</li>
      <li><b>Service stops with reason</b>: SCM outcome codes (<code>stopped</code>, <code>already-stopped</code>, <code>access-denied</code>, <code>cannot-stop</code>, <code>stop-timeout</code>, <code>dependent-running</code>…) in the log; command line is off by default, redacted when enabled, logs rotate after 30 days / 10 MB.</li>
      <li><b>Signed updates</b>: every release is signed with minisign; the app verifies the signature before installing and rolls back to the previous exe if the new one does not start. <code>einherjar.exe verify file.exe</code> checks by hand.</li>
      <li><b>Atomic state &amp; lock</b>: <code>state.json</code> is written after every action (.bak kept); a lock prevents two runs/restores at once (GUI + CLI); an incomplete restore stays pending with only the missing items.</li>
      <li><b>Protected processes</b>: system and critical processes (system, smss, csrss, winlogon, services, lsass, svchost, dwm, einherjar…) are never touched, even if written in a rule or in <code>extra_kill</code>; they are cleaned out of the config.</li>
      <li><b>"Keep open" wins</b> over Bench: a program kept open is never closed by Bench 'em All either.</li>
      <li><code>fdPHost</code>, <code>RmSvc</code> may stay due to active dependencies: harmless.</li>
      <li>~230 processes left? ~150 are system (session 0); keeping Hermes adds ~45.</li>
      <li>No NVIDIA overlay? «Keep NVIDIA Overlay» must be on. App not back? check <code>restore-*.jsonl</code>.</li></ul>` },
  ]
};

function renderHelp() {
  const secs = HELP[lang] || HELP.it;
  $("helpBody").innerHTML = secs.map(s => `<section class="help-sec"><h3>${s.t}</h3>${s.h}</section>`).join("");
}

// ---------------------------------------------------------------- ONBOARDING
let obStep = 0;

function showOnboard() {
  obStep = 0;
  $("onboard").classList.remove("hidden");
  obRender();
}

function obRender() {
  const box = $("obBox");
  if (obStep === 0) {
    box.innerHTML = `
      <div class="ob-step">
        <div class="ob-head"><img src="logo.png" class="ob-logo" alt="" /><h2>${tr("obTitle")}</h2></div>
        <p>${tr("obIntro")}</p>
        <div class="ob-actions">
          <button id="obNext" class="btn primary">${tr("obNext")} →</button>
        </div>
      </div>`;
    $("obNext").addEventListener("click", () => { obStep = 1; obRender(); });
    return;
  }
  // step 1: scelta dei programmi in evidenza
  const build = () => {
    let cand = (rows || []).filter(r => r.class === "new").slice(0, 40);
    if (!cand.length) {
      // PC gia' classificato: offri le app che verrebbero comunque chiuse/condizionali
      cand = (rows || []).filter(r => ["kill", "cond", "bench"].includes(r.class)).slice(0, 30);
    }
    const list = cand.length
      ? cand.map(r => `<div class="ob-row">
          <label class="ob-chk"><input type="checkbox" data-ob-name="${escHtml(r.name)}" /> <span>${escHtml(r.name)}</span>
          <span class="ob-meta">${r.mb} MB${r.count > 1 ? " · " + r.count + "x" : ""}</span></label>
          <select class="ob-act" data-ob-act="${escHtml(r.name)}">
            <option value="kill">${tr("chipKill")}</option>
            <option value="keep">${tr("chipKeep")}</option>
            <option value="bench">${tr("clsBench")}</option>
          </select>
        </div>`).join("")
      : `<p class="ob-empty">—</p>`;
    box.innerHTML = `
      <div class="ob-step">
        <h2>${tr("obStep2Title")}</h2>
        <p>${tr("obStep2Text")}</p>
        <div class="ob-list">${list}</div>
        <div class="ob-row ob-addrow">
          <input id="obAddName" class="ob-input" placeholder="${tr("chipAddPlaceholder")}" />
          <select id="obAddAct" class="ob-act">
            <option value="kill">${tr("chipKill")}</option>
            <option value="keep">${tr("chipKeep")}</option>
            <option value="bench">${tr("clsBench")}</option>
          </select>
        </div>
        <div class="ob-actions">
          <button id="obSkip" class="btn">${tr("obNone")}</button>
          <button id="obSave" class="btn primary">${tr("obConfirm")}</button>
        </div>
        <p class="ob-note">${tr("obSkipNote")}</p>
        <p class="ob-note">${obDefaultsText()}</p>
      </div>`;
    decorateChecks(box);
    $("obSkip").addEventListener("click", finishOnboard);
    $("obSave").addEventListener("click", () => {
      const picked = {};
      box.querySelectorAll("input[data-ob-name]:checked").forEach(cb => {
        const name = cb.dataset.obName;
        const sel = box.querySelector(`select[data-ob-act="${name}"]`);
        picked[name] = sel ? sel.value : "kill";
      });
      const manual = ($("obAddName").value || "").trim().toLowerCase().replace(/\.exe$/, "");
      if (manual) picked[manual] = $("obAddAct").value;
      finishOnboard(picked);
    });
  };
  if (rows && rows.length) build(); else refreshRows().then(build);
}

function obDefaultsText() {
  const n = (rows || []).filter(r => r.class === "kill").length;
  const m = svcRows.filter(r => r.running && !r.kept).length;
  return tr("obDefaultsNote").replace("{n}", n).replace("{m}", m);
}

function finishOnboard(picked) {
  cfg.chips = cfg.chips || [];
  cfg.extra_bench = cfg.extra_bench || [];
  Object.keys(picked || {}).forEach(name => {
    const act = picked[name];
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
    cfg.extra_bench = cfg.extra_bench.filter(x => x !== name);
    if (act === "bench") { cfg.extra_bench.push(name); cfg.chips = cfg.chips.filter(c => c.name !== name); return; }
    const action = act === "keep" ? "keep" : "kill";
    const ex = cfg.chips.find(c => c.name === name);
    if (ex) ex.action = action; else cfg.chips.push({ name, action });
    if (action === "kill") cfg.extra_kill.push(name); else cfg.extra_keep.push(name);
  });
  cfg.onboarded = true;
  $("onboard").classList.add("hidden");
  saveCfg().then(() => { renderChips(); if (view === "adv") refreshRows(); });
}

function pushLog(line) {
  const el = $("pLog");
  el.textContent += (el.textContent ? "\n" : "") + line;
  el.scrollTop = el.scrollHeight;
}

async function saveCfg() {
  try { cfg = await window.__TAURI__.core.invoke("set_config", { cfg }); } catch (e) {}
  renderChips();
}

function finishBar(label) {
  $("pFill").style.width = "100%";
  $("pPct").textContent = "100%";
  $("pPhase").textContent = label || "done";
  $("pCur").textContent = "Completato";
  $("pTime").textContent = "";
}

function setBusy(b) {
  busy = b;
  ["btnGaming", "btnBench", "btnRestore"].forEach(id => { if ($(id)) $(id).disabled = b; });
}

function showProgress(show) {
  $("progress").classList.toggle("hidden", !show);
  if (show) { $("pLog").textContent = ""; $("pFill").style.width = "0%"; $("pPct").textContent = "0%"; }
}

async function doRun(mode, exclude) {
  if (busy) return;
  const dry = $("chkDry").checked;
  lastRunMode = mode;
  setBusy(true); showProgress(true); $("result").classList.add("hidden");
  window.__lastResult = null;
  try {
    const s = await window.__TAURI__.core.invoke("run_mode", { mode, dryRun: dry, exclude: exclude || [] });
    window.__lastResult = { kind: "run", data: s };
    finishBar(lang === "it" ? "fatto" : "done");
    renderResult();
    await refreshStats();
  } catch (e) {
    const msg = String((e && e.message) ? e.message : e);
    pushLog("ERRORE: " + msg);
    finishBar(lang === "it" ? "errore" : "error");
    window.__lastResult = { kind: "error", data: { message: msg } };
    renderResult();
  }
  setBusy(false);
  refreshRows(); refreshSvcs();
}

async function doRestore() {
  if (busy) return;
  const dry = $("chkDry").checked;
  setBusy(true); showProgress(true); $("result").classList.add("hidden");
  try {
    const o = await window.__TAURI__.core.invoke("restore_now", { dryRun: dry });
    window.__lastResult = { kind: "restore", data: o };
    finishBar(lang === "it" ? "fatto" : "done");
    renderResult();
    await refreshStats();
  } catch (e) {
    const msg = String((e && e.message) ? e.message : e);
    pushLog("ERRORE: " + msg);
    finishBar(lang === "it" ? "errore" : "error");
    window.__lastResult = { kind: "error", data: { message: msg } };
    renderResult();
  }
  setBusy(false);
  refreshRows();
}

// Note del ripristino: {name, code} -> "nome (motivo tradotto)"
function noteList(arr) {
  return (arr || []).map(n => {
    const k = "code_" + n.code;
    const label = tr(k) === k ? escHtml(n.code) : tr(k);
    return `${escHtml(n.name)} (${escHtml(label)})`;
  }).join(", ");
}

// Confronto con la corsa Bench precedente: RAM/VRAM libera dopo, processi chiusi, tempo.
function renderBenchCompare(s) {
  const p = s.bench_prev;
  if (!p) return `<div class="wide">${tr("benchCmpTitle")}: ${tr("benchCmpNone")}</div>`;
  const gb = (mb) => (mb / 1024).toFixed(1);
  const d = (now, prev, unit) => {
    const delta = now - prev;
    const sign = delta > 0 ? "+" : "";
    return `${now}${unit ? " " + unit : ""} <span class="muted">(${sign}${delta}${unit ? " " + unit : ""} · ${tr("benchCmpPrev")} ${prev}${unit ? " " + unit : ""})</span>`;
  };
  const rows = [];
  rows.push(`<div><span class="k">${tr("benchCmpRam")}:</span> ${d(s.after_free_mb, p.after_free_mb, "MB")} · ${gb(s.after_free_mb)} GB</div>`);
  if (s.vram_total_mb > 0 && p.vram_free_after_mb > 0) {
    rows.push(`<div><span class="k">${tr("benchCmpVram")}:</span> ${d(s.vram_free_after_mb, p.vram_free_after_mb, "MB")}</div>`);
  }
  rows.push(`<div><span class="k">${tr("benchCmpKilled")}:</span> ${d(s.killed, p.killed, "")} · <span class="k">${tr("benchCmpTime")}:</span> ${d(s.elapsed_s, p.elapsed_s, "s")}</div>`);
  return `<div class="wide"><b>${tr("benchCmpTitle")}</b> <span class="muted">(${tr("benchCmpPrev")}: ${escHtml((p.ts || "").slice(0, 16).replace("T", " "))})</span><br>${rows.join("")}</div>`;
}

function renderResult() {
  const box = $("result");
  const r = window.__lastResult;
  if (!r) { box.classList.add("hidden"); return; }
  box.classList.remove("hidden");
  if (r.kind === "error") {
    box.innerHTML = `<div class="wide warnline">${escHtml(r.data.message || "")}</div>`;
    return;
  }
  if (r.kind === "run") {
    const s = r.data;
    box.innerHTML = `
      <div class="cell"><div class="k">${tr("resBefore")} → ${tr("resAfter")}</div><div class="v">${s.before_count} → ${s.after_count}</div></div>
      <div class="cell"><div class="k">${tr("resKilled")}</div><div class="v">${s.killed} (${s.services} ${tr("resSvc").toLowerCase()})</div></div>
      <div class="cell"><div class="k">${tr("resFreed")}</div><div class="v">${(s.freed_mb / 1024).toFixed(1)} GB</div></div>
      <div class="cell"><div class="k">${tr("resTime")}</div><div class="v">${s.elapsed_s}s</div></div>
      ${s.vram_total_mb > 0 ? `<div class="cell"><div class="k">${tr("resVram")}</div><div class="v">${(s.vram_free_before_mb / 1024).toFixed(1)} → ${(s.vram_free_after_mb / 1024).toFixed(1)} GB</div></div>` : ""}
      <div class="wide">${tr("resFree")}: ${(s.before_free_mb / 1024).toFixed(1)} → ${(s.after_free_mb / 1024).toFixed(1)} GB${s.vram_total_mb > 0 ? ` · VRAM ${(s.vram_free_before_mb / 1024).toFixed(1)} → ${(s.vram_free_after_mb / 1024).toFixed(1)} / ${(s.vram_total_mb / 1024).toFixed(1)} GB` : ""} · ${tr("logPath")}: ${s.log_path}${s.dry_run ? " · " + tr("dryNote") : ""}${cfg && cfg.flags.keep_hermes ? " · Hermes tenuto (flag)" : ""}</div>
      ${s.stream_guard ? `<div class="wide">${tr("resGuardOn")}</div>` : ""}
      ${s.admin === false && !s.dry_run ? `<div class="wide warnline">${tr("resNoAdmin")}</div>` : ""}
      ${s.mode === "bench" ? renderBenchCompare(s) : ""}
      <div class="res-actions">
        <span class="wide" style="flex:1;text-align:left">${tr("resFailedL")}: ${s.failed || 0} · ${tr("resGoneL")}: ${s.gone || 0} · ${tr("resChangedL")}: ${s.changed || 0} · ${tr("resExcludedL")}: ${s.excluded || 0} · ${tr("resSvcFailL")}: ${s.svc_failed || 0}</span>
        ${(s.failed || s.changed) ? `<button id="resRetry" class="btn small" title="${tr("resRetryTip")}">${tr("resRetry")}</button>` : ""}
      </div>`;
  } else {
    const o = r.data;
    box.innerHTML = `
      <div class="cell"><div class="k">${tr("restoredOk")}</div><div class="v">${o.dry_run ? "DRY-RUN" : (o.partial ? tr("resPartialShort") : "OK")}</div></div>
      <div class="cell"><div class="k">${tr("restoredSvc")}</div><div class="v">${o.services_ok.length}</div></div>
      <div class="cell"><div class="k">${tr("restoredApps")}</div><div class="v">${o.apps.length}</div></div>
      <div class="cell"><div class="k">${tr("resTime")}</div><div class="v">${o.elapsed_s}s</div></div>
      <div class="wide">${escHtml(o.source)}${o.services_warn.length ? " · warn: " + noteList(o.services_warn) : ""}${o.hermes.length ? " · hermes: " + escHtml(o.hermes.join(", ")) : ""}</div>
      ${(o.skipped && o.skipped.length) ? `<div class="wide">${tr("resSkippedL")}: ${noteList(o.skipped)}</div>` : ""}
      ${o.partial ? `<div class="wide warnline">${tr("resPartial")} ${escHtml((o.remaining || []).join(", "))}</div>` : ""}`;
  }
}

let bootWarn = "";

// ---------------------------------------------------------------- AGGIORNAMENTI
let upd = null, updAt = 0, updBusy = false;
const escHtml = (s) => String(s == null ? "" : s).replace(/[&<>"'`]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;", "`": "&#96;" }[c]));

function updTitle() {
  const b = $("verBtn");
  if (!b) return;
  b.title = upd && upd.has_update ? tr("tipVerNew") + "v" + upd.latest : tr("tipVer");
}

async function checkUpdate(show) {
  if (updBusy && !show) return;
  updBusy = true;
  if (show) renderUpdateModal(true);
  try {
    const r = await window.__TAURI__.core.invoke("check_update");
    upd = r || null;
  } catch (e) {
    upd = { current: (sys && sys.version) || "", latest: "", has_update: false, error: String(e || "errore") };
  }
  updAt = Date.now();
  updBusy = false;
  const dot = $("verDot");
  if (dot) dot.classList.toggle("hidden", !(upd && upd.has_update));
  updTitle();
  if (!$("updModal").classList.contains("hidden")) renderUpdateModal(false);
}

function renderUpdateModal(checking) {
  const b = $("updBody");
  if (!b) return;
  const go = $("updGo");
  if (checking || !upd) {
    b.innerHTML = `<p class="upd-state">${tr("updChecking")}</p>`;
    go.classList.add("hidden");
    return;
  }
  const cur = upd.current || (sys && sys.version) || "";
  let html = `<div class="upd-rows"><span class="k">${tr("updCurrent")}</span><span class="v">v${escHtml(cur)}</span>`;
  if (upd.error) {
    html += `<span class="k">${tr("updLatest")}</span><span class="v upd-err">${escHtml(upd.error)}</span></div>`;
    b.innerHTML = html;
    go.classList.add("hidden");
    return;
  }
  const lat = upd.latest || cur;
  html += `<span class="k">${tr("updLatest")}</span><span class="v ${upd.has_update ? "new" : "upd-ok"}">v${escHtml(lat)}${upd.has_update ? " — " + tr("updAvailable") : ""}</span></div>`;
  if (!upd.has_update) html += `<p class="upd-ok">${tr("updUpToDate")}</p>`;
  if (upd.has_update) {
    if (upd.notes) html += `<div class="upd-notes"><b>${tr("updNotes")}</b>\n${escHtml(upd.notes)}</div>`;
    html += `<p class="upd-note">${tr("updKeeps")}</p>`;
    go.classList.remove("hidden");
    go.disabled = false;
  } else {
    go.classList.add("hidden");
  }
  b.innerHTML = html;
}

function openUpdateModal() {
  const m = $("updModal");
  if (!m) return;
  m.classList.remove("hidden");
  if (!upd || Date.now() - updAt > 600000) checkUpdate(true);
  else renderUpdateModal(false);
}

async function boot() {
  try { cfg = await window.__TAURI__.core.invoke("get_config");
    normalizeChips(); } catch (e) { cfg = null; bootWarn = String((e && e.message) ? e.message : e); }
  if (!cfg) cfg = { lang: "it", flags: { keep_overlay: true, keep_hermes: false, keep_edge: false, kill_steam: false, keep_streaming: false }, extra_kill: [], extra_keep: [], extra_bench: [], chips: [], onboarded: true, stream_guard: true };
  cfg.extra_kill = cfg.extra_kill || []; cfg.extra_keep = cfg.extra_keep || []; cfg.extra_bench = cfg.extra_bench || []; cfg.extra_keep_svc = cfg.extra_keep_svc || []; cfg.chips = cfg.chips || [];
  lang = cfg.lang || "it";
  applyLang();
  await refreshStats();
  refreshSvcs();
  applyCfgToInputs();
  decorateChecks(document);

  try {
    await window.__TAURI__.event.listen("progress", (ev) => {
      const p = ev.payload;
      if (p.line) pushLog(p.line);
      else pushLog(`[${p.pct}%] ${p.phase} ${p.current} (${p.elapsed}s)`);
      $("pPhase").textContent = p.phase;
      $("pPct").textContent = p.pct + "%";
      $("pTime").textContent = p.elapsed + "s";
      $("pFill").style.width = Math.max(0, Math.min(100, p.pct)) + "%";
      $("pCur").textContent = p.current;
    });
  } catch (e) {}

  $("langBtn").addEventListener("click", async () => {
    lang = lang === "it" ? "en" : "it";
    if (cfg) { cfg.lang = lang; await saveCfg(); }
    applyLang(); renderResult();
  });
  $("tabEasy").addEventListener("click", () => setView("easy"));
  $("tabAdv").addEventListener("click", () => setView("adv"));
  $("tabLore").addEventListener("click", () => setView("lore"));
  $("tabHelp").addEventListener("click", () => setView("help"));
  $("btnOnboard").addEventListener("click", () => showOnboard());
  $("btnGaming").addEventListener("click", () => openPreview("gaming"));
  $("btnBench").addEventListener("click", () => openPreview("bench"));
  $("btnRestore").addEventListener("click", () => doRestore());
  $("btnRefresh").addEventListener("click", refreshRows);
  $("search").addEventListener("input", renderRows);
  $("progClass").addEventListener("change", renderRows);
  bindSort("#progTable", progSort, renderRows);
  bindSort("#svcTable", svcSort, renderSvcTable);
  $("flagChips").addEventListener("click", (e) => {
    const b = e.target.closest("button.chipbtn, button.chipx");
    if (b && !b.closest("#chipForm")) toggleChip(b);
  });

  $("subProg").addEventListener("click", () => setAdvTab("prog"));
  $("subSvc").addEventListener("click", () => setAdvTab("svc"));
  $("btnSvcRefresh").addEventListener("click", refreshSvcs);
  $("svcSearch").addEventListener("input", renderSvcTable);
  $("svcFilter").addEventListener("change", renderSvcTable);
  $("svcTbody").addEventListener("click", async (e) => {
    const b = e.target.closest("button[data-svc-act]");
    if (!b) return;
    const name = b.dataset.svc, act = b.dataset.svcAct;
    cfg.extra_keep_svc = (cfg.extra_keep_svc || []).filter(x => x.toLowerCase() !== name.toLowerCase());
    if (act === "keep") cfg.extra_keep_svc.push(name);
    await saveCfg();
    await refreshSvcs();
  });

  document.querySelectorAll("#fOverlay,#fHermes,#fEdge,#fSteam,#fStream,#fDocker,#fWsl,#fLogCmd,#fGuard").forEach(el => {
    el.addEventListener("change", async () => {
      cfg.flags.keep_overlay = $("fOverlay").checked;
      cfg.flags.keep_hermes = $("fHermes").checked;
      cfg.flags.keep_edge = $("fEdge").checked;
      cfg.flags.kill_steam = $("fSteam").checked;
      cfg.flags.keep_streaming = $("fStream").checked;
      cfg.flags.kill_docker = $("fDocker").checked;
      cfg.flags.kill_wsl = $("fWsl").checked;
      cfg.log_cmd = $("fLogCmd").checked;
      cfg.stream_guard = $("fGuard").checked;
      await saveCfg();
      refreshRows(); renderChips();
    });
  });

  $("tbody").addEventListener("click", async (e) => {
    const w = e.target.closest("button[data-why]");
    if (w) { openWhy(w.dataset.why); return; }
    const b = e.target.closest("button[data-act]");
    if (!b) return;
    const name = b.dataset.name, act = b.dataset.act;
    const drop = (arr) => (arr || []).filter(x => x !== name);
    cfg.extra_kill = drop(cfg.extra_kill);
    cfg.extra_keep = drop(cfg.extra_keep);
    cfg.extra_bench = drop(cfg.extra_bench);
    if (act === "keep") cfg.extra_keep.push(name);
    if (act === "kill") cfg.extra_kill.push(name);
    if (act === "bench") cfg.extra_bench.push(name);
    await saveCfg();
    renderChips();
    await refreshRows();
  });

  $("elevBtn").addEventListener("click", async () => {
    try { await window.__TAURI__.core.invoke("relaunch_admin"); } catch (e) {}
  });

  $("prevRun").addEventListener("click", async () => {
    if (!prevState || busy) return;
    const mode = prevState.mode;
    const excl = [];
    document.querySelectorAll("#prevBody input[data-excl]").forEach(cb => { if (!cb.checked) excl.push(cb.dataset.excl.toLowerCase()); });
    const st = prevState;
    prevState = null;
    closeModal($("prevModal"));
    if (st) await doRun(mode, excl);
  });
  $("prevCancel").addEventListener("click", () => { prevState = null; closeModal($("prevModal")); });
  $("prevModal").addEventListener("click", (e) => { if (e.target === $("prevModal")) { prevState = null; closeModal($("prevModal")); } });
  $("whyClose").addEventListener("click", () => closeModal($("whyModal")));
  $("whyModal").addEventListener("click", (e) => { if (e.target === $("whyModal")) closeModal($("whyModal")); });
  $("result").addEventListener("click", (e) => {
    if (e.target.closest("#resRetry")) doRun(lastRunMode, []);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Escape") return;
    const ids = ["prevModal", "whyModal", "updModal", "onboard"];
    for (const id of ids) {
      const el = $(id);
      if (!el || el.classList.contains("hidden")) continue;
      // l'onboarding al primo avvio non si chiude con Esc: e' obbligatorio
      if (id === "onboard" && !(cfg && cfg.onboarded)) continue;
      if (id === "prevModal") prevState = null;
      closeModal(el);
      break;
    }
  });
  ["onboard", "updModal", "prevModal", "whyModal"].forEach(id => {
    const el = $(id);
    if (el) { el.setAttribute("role", "dialog"); el.setAttribute("aria-modal", "true"); }
  });

  $("verBtn").addEventListener("click", openUpdateModal);
  $("updClose").addEventListener("click", () => $("updModal").classList.add("hidden"));
  $("updModal").addEventListener("click", (e) => { if (e.target === $("updModal")) $("updModal").classList.add("hidden"); });
  $("updRecheck").addEventListener("click", () => checkUpdate(true));
  $("updOpen").addEventListener("click", () => {
    const url = (upd && upd.page) || "https://github.com/kiwivda/einherjar/releases";
    window.__TAURI__.core.invoke("open_url", { url }).catch(() => {});
  });
  $("updGo").addEventListener("click", async () => {
    if (updBusy) return;
    updBusy = true;
    $("updGo").disabled = true;
    $("updBody").insertAdjacentHTML("beforeend", `<p id="updState" class="upd-state">${tr("updDownloading")}</p>`);
    try {
      await window.__TAURI__.core.invoke("apply_update");
      const st = $("updState");
      if (st) st.textContent = tr("updRestarting");
      await window.__TAURI__.core.invoke("exit_now");
    } catch (e) {
      const st = $("updState");
      if (st) st.textContent = tr("updErrPrefix") + (e && e.message ? e.message : e);
      $("updGo").disabled = false;
      updBusy = false;
    }
  });

  checkUpdate(false);
  refreshRows();

  // statistiche aggiornate solo quando la finestra e' visibile
  setInterval(() => { if (document.visibilityState === "visible" && !busy) refreshStats(); }, 5000);
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") refreshStats();
  });

  if (cfg && !cfg.onboarded) showOnboard();
}

function applyCfgToInputs() {
  if (!cfg) return;
  $("fOverlay").checked = !!cfg.flags.keep_overlay;
  $("fHermes").checked = !!cfg.flags.keep_hermes;
  $("fEdge").checked = !!cfg.flags.keep_edge;
  $("fSteam").checked = !!cfg.flags.kill_steam;
  $("fStream").checked = !!cfg.flags.keep_streaming;
  $("fDocker").checked = cfg.flags.kill_docker !== false;
  $("fWsl").checked = cfg.flags.kill_wsl !== false;
  $("fLogCmd").checked = !!cfg.log_cmd;
  $("fGuard").checked = cfg.stream_guard !== false;
}

window.addEventListener("DOMContentLoaded", boot);
