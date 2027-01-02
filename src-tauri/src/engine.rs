// Motore Einherjar: snapshot, regole, piano, esecuzione, stato, restore, log.
use crate::rules;
use crate::sys;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const DATA_DIR_NAME: &str = "Einherjar";

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join(DATA_DIR_NAME)
}
pub fn log_dir() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()))
        .join(DATA_DIR_NAME)
        .join("logs")
}
pub fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d_%H%M%S").to_string()
}
pub fn now_iso() -> String {
    chrono::Local::now().to_rfc3339()
}

// ---------------------------------------------------------------------------
// Config / Flag / Stato
// ---------------------------------------------------------------------------
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Flags {
    pub keep_overlay: bool,
    pub keep_hermes: bool,
    pub keep_edge: bool,
    pub kill_steam: bool,
    pub keep_streaming: bool,
    /// Chiudi Docker Desktop in Gaming/Bench (default: si')
    pub kill_docker: bool,
    /// Spegni WSL in Gaming/Bench (default: si')
    pub kill_wsl: bool,
}
impl Default for Flags {
    fn default() -> Self {
        Self {
            keep_overlay: true,
            keep_hermes: false,
            keep_edge: false,
            kill_steam: false,
            keep_streaming: false,
            kill_docker: true,
            kill_wsl: true,
        }
    }
}

/// Interruttore scelto dall'utente: un programma messo "in evidenza" nella riga
/// dei chip in Easy. action: "kill" (predefinito: chiudilo) | "keep" (tienilo).
/// Lo stato on/off vive nelle liste extra_kill / extra_keep.
#[derive(Clone, Serialize, Deserialize)]
pub struct Chip {
    pub name: String,
    #[serde(default = "def_kill")]
    pub action: String,
}
fn def_kill() -> String {
    "kill".into()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub lang: String,
    pub flags: Flags,
    pub extra_kill: Vec<String>,
    pub extra_keep: Vec<String>,
    /// Nomi marcati dall'utente come "Bench": si chiudono solo in modalita' Bench.
    pub extra_bench: Vec<String>,
    /// Servizi Windows da NON fermare (restano attivi anche durante Kill 'em All).
    pub extra_keep_svc: Vec<String>,
    pub chips: Vec<Chip>,
    /// true dopo che l'utente ha completato (o saltato esplicitamente) l'onboarding
    pub onboarded: bool,
    /// Scrivi la command line completa nel log (di default solo il percorso, con redazione dei segreti)
    pub log_cmd: bool,
    /// Streaming Guard: se c'e' un client collegato al host di streaming (Apollo/Sunshine) non lo chiude
    pub stream_guard: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self { lang: "it".into(), flags: Flags::default(), extra_kill: vec![], extra_keep: vec![], extra_bench: vec![], extra_keep_svc: vec![], chips: vec![], onboarded: false, log_cmd: false, stream_guard: true }
    }
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}
pub fn state_path() -> PathBuf {
    data_dir().join("state.json")
}

/// Nota persistente per i problemi di configurazione/stato trovati all'avvio.
fn boot_warning(msg: &str) {
    let _ = fs::create_dir_all(log_dir());
    let line = format!("{} {}\n", now_iso(), msg);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log_dir().join("warnings.log")) {
        use std::io::Write;
        let _ = f.write_all(line.as_bytes());
    }
}

/// Scrittura atomica: copia `.bak` della versione precedente, file temporaneo nella stessa
/// cartella, poi rename (su Windows sostituisce il file esistente in un colpo solo).
pub fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let fname = path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&dir).map_err(|e| format!("cartella {}: {}", dir.display(), e))?;
    if path.exists() {
        let _ = fs::copy(path, dir.join(format!("{}.bak", fname)));
    }
    let tmp = dir.join(format!("{}.tmp", fname));
    fs::write(&tmp, content).map_err(|e| format!("scrittura {}: {}", fname, e))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("sostituzione {}: {}", fname, e)
    })
}

/// Carica la configurazione; Err solo se il file esiste ma non e' leggibile (viene copiato
/// in config.json.bak). File assente = valori predefiniti.
pub fn try_load_config() -> Result<Config, String> {
    let p = config_path();
    let txt = match fs::read_to_string(&p) {
        Ok(x) => x,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(format!("lettura config.json: {}", e)),
    };
    match serde_json::from_str::<Config>(&txt) {
        Ok(mut c) => {
            sanitize_config(&mut c);
            Ok(c)
        }
        Err(e) => {
            let _ = fs::copy(&p, p.with_file_name("config.json.bak"));
            Err(format!("config.json illeggibile ({}): copia in config.json.bak, uso i valori predefiniti", e))
        }
    }
}

pub fn load_config() -> Config {
    match try_load_config() {
        Ok(c) => c,
        Err(e) => {
            boot_warning(&e);
            Config::default()
        }
    }
}

/// Salva la configurazione (atomico). Err in caso di errore di scrittura.
pub fn save_config(cfg: &Config) -> Result<(), String> {
    let txt = serde_json::to_string_pretty(cfg).map_err(|e| format!("config: {}", e))?;
    write_atomic(&config_path(), &txt)
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct AppEntry {
    pub name: String,
    pub path: String,
    pub cmd: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct HermesState {
    pub killed: bool,
    pub desktop_path: String,
    pub gateway: bool,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct State {
    pub active: bool,
    pub since: String,
    pub updated: String,
    pub services: Vec<String>,
    pub apps: Vec<AppEntry>,
    pub docker: bool,
    pub wsl: bool,
    pub hermes: HermesState,
    pub bench: bool,
    /// true se l'ultimo ripristino e' rimasto incompleto (voci in remaining)
    pub partial: bool,
}

pub fn try_load_state() -> Result<State, String> {
    let p = state_path();
    let txt = match fs::read_to_string(&p) {
        Ok(x) => x,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(State::default()),
        Err(e) => return Err(format!("lettura state.json: {}", e)),
    };
    match serde_json::from_str::<State>(&txt) {
        Ok(s) => Ok(s),
        Err(e) => {
            let _ = fs::copy(&p, p.with_file_name("state.json.bak"));
            Err(format!("state.json illeggibile: {}", e))
        }
    }
}

pub fn load_state() -> State {
    match try_load_state() {
        Ok(s) => s,
        Err(e) => {
            boot_warning(&e);
            State::default()
        }
    }
}

/// Salva lo stato (atomico). Err in caso di errore di scrittura.
pub fn save_state(st: &State) -> Result<(), String> {
    let mut s = st.clone();
    s.updated = now_iso();
    let txt = serde_json::to_string_pretty(&s).map_err(|e| format!("stato: {}", e))?;
    write_atomic(&state_path(), &txt)
}

// ---------------------------------------------------------------------------
// Snapshot processi
// ---------------------------------------------------------------------------
#[derive(Clone)]
pub struct ProcInfo {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub exe: String,
    pub cmd: String,
    pub mem_mb: f64,
    pub session: u32,
    /// Creation time FILETIME (0 se non accessibile): identifica l'istanza del PID
    pub created: u64,
}

pub fn norm(name: &str) -> String {
    let mut s = name.trim().to_lowercase();
    if s.ends_with(".exe") {
        s.truncate(s.len() - 4);
    }
    s
}

pub fn snapshot() -> Vec<ProcInfo> {
    let mut s = sysinfo::System::new_all();
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let wts = sys::wts_sessions();
    s.processes()
        .iter()
        .map(|(pid, p)| ProcInfo {
            pid: pid.as_u32(),
            ppid: p.parent().map(|x| x.as_u32()).unwrap_or(0),
            name: norm(&p.name().to_string_lossy()),
            exe: p.exe().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(),
            cmd: p.cmd().iter().map(|x| x.to_string_lossy().to_string()).collect::<Vec<_>>().join(" "),
            mem_mb: p.memory() as f64 / 1048576.0,
            // WTS conosce la sessione anche per i processi di SYSTEM (sysinfo li lascia a MAX)
            session: wts.get(&pid.as_u32())
                .copied()
                .or_else(|| sys::pid_session(pid.as_u32()))
                .or_else(|| p.session_id().map(|x| x.as_u32()))
                .unwrap_or(u32::MAX),
            created: sys::process_create_time(pid.as_u32()).unwrap_or(0),
        })
        .collect()
}

#[derive(Clone, Serialize)]
pub struct Stats {
    pub count: usize,
    pub free_mb: u64,
    pub total_mb: u64,
}
pub fn stats(procs: usize) -> Stats {
    let mut s = sysinfo::System::new();
    s.refresh_memory();
    Stats { count: procs, free_mb: s.free_memory() / 1048576, total_mb: s.total_memory() / 1048576 }
}


// ---------------------------------------------------------------------------
// Streaming Guard, VRAM, cronologia bench
// ---------------------------------------------------------------------------
/// Porte usate da Apollo/Sunshine e dai client (Moonlight) per video, controllo e audio.
pub const STREAM_PORTS: &[u16] = &[47984, 47989, 47990, 48010, 47998, 47999, 48000, 48002];

#[derive(Clone, Serialize, Default)]
pub struct StreamStatus {
    pub host: String,
    pub host_running: bool,
    /// c'e' una connessione attiva verso/da un host di streaming (client collegato)
    pub client_connected: bool,
}

/// Processi del host di streaming (Apollo/Sunshine).
pub fn is_stream_proc(name: &str) -> bool {
    matches!(name, "apollo" | "sunshine" | "sunshinesvc" | "encoderserver" | "apollo service")
}

/// Stato dello streaming in questo momento: host in esecuzione e client collegato.
pub fn stream_status() -> StreamStatus {
    let snap = snapshot();
    let host = snap
        .iter()
        .find(|p| is_stream_proc(&p.name))
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let host_pids: Vec<u32> = snap.iter().filter(|p| is_stream_proc(&p.name)).map(|p| p.pid).collect();
    let conns = sys::netstat_tcp();
    let client_connected = conns.iter().any(|(lp, rp, est, pid)| {
        if !*est {
            return false;
        }
        // porta di streaming da una delle due parti, oppure connessione del processo host
        let port_match = STREAM_PORTS.contains(lp) || STREAM_PORTS.contains(rp);
        port_match || host_pids.contains(pid)
    });
    let host_running = !host.is_empty();
    StreamStatus { host, host_running, client_connected }
}

/// La protezione streaming e' attiva? (impostazione accesa + un client e' collegato)
pub fn guard_active(cfg: &Config) -> bool {
    cfg.stream_guard && stream_status().client_connected
}

/// Una voce di una corsa Bench (per il confronto before/after fra due esecuzioni).
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct BenchRun {
    pub ts: String,
    pub before_free_mb: u64,
    pub after_free_mb: u64,
    pub vram_total_mb: u64,
    pub vram_free_before_mb: u64,
    pub vram_free_after_mb: u64,
    pub before_count: usize,
    pub after_count: usize,
    pub killed: u32,
    pub freed_mb: u64,
    pub elapsed_s: u64,
}
pub const BENCH_HISTORY_MAX: usize = 30;
pub fn bench_history_path() -> PathBuf {
    data_dir().join("bench-runs.json")
}
pub fn load_bench_history() -> Vec<BenchRun> {
    match fs::read_to_string(bench_history_path()) {
        Ok(txt) => serde_json::from_str::<Vec<BenchRun>>(&txt).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}
/// Tiene solo le ultime BENCH_HISTORY_MAX voci.
pub fn trim_bench_history(mut v: Vec<BenchRun>) -> Vec<BenchRun> {
    if v.len() > BENCH_HISTORY_MAX {
        let cut = v.len() - BENCH_HISTORY_MAX;
        v.drain(0..cut);
    }
    v
}
pub fn save_bench_history(v: &[BenchRun]) -> Result<(), String> {
    let txt = serde_json::to_string_pretty(v).map_err(|e| format!("cronologia bench: {}", e))?;
    write_atomic(&bench_history_path(), &txt)
}

/// Percorso di installazione di Docker Desktop (solo da Program Files, mai dallo snapshot).
pub fn docker_exe() -> String {
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    format!("{}\\Docker\\Docker\\Docker Desktop.exe", pf)
}

/// Quali dei 5 interruttori hanno senso su questo PC (software installato/rilevato).
/// Usato dalla UI per mostrare solo i chip pertinenti; l'utente puo' comunque
/// avere un flag visibile se l'ha cambiato dal default.
pub fn flag_presence() -> Vec<String> {
    use std::path::Path;
    let mut out: Vec<String> = Vec::new();
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".into());
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let has_file = |p: String| Path::new(&p).exists();

    if has_file(format!("{pf86}\\Microsoft\\Edge\\Application\\msedge.exe"))
        || has_file(format!("{pf}\\Microsoft\\Edge\\Application\\msedge.exe"))
    {
        out.push("keep_edge".into());
    }
    if has_file(format!("{pf86}\\Steam\\steam.exe")) || has_file(format!("{pf}\\Steam\\steam.exe")) {
        out.push("kill_steam".into());
    }
    if has_file(docker_exe()) {
        out.push("kill_docker".into());
    }
    if Path::new(&sys::sys_file("wsl.exe")).exists() {
        out.push("kill_wsl".into());
    }
    if has_file(format!("{pf}\\NVIDIA Corporation\\NVIDIA App\\CEF\\NVIDIA Overlay.exe"))
        || has_file(format!("{pf}\\NVIDIA Corporation\\NVIDIA Overlay\\CEF\\NVIDIA Overlay.exe"))
        || has_file(format!("{pf86}\\NVIDIA Corporation\\NVIDIA Overlay\\CEF\\NVIDIA Overlay.exe"))
    {
        out.push("keep_overlay".into());
    }
    if Path::new(&format!("{local}\\hermes\\hermes-agent")).exists() {
        out.push("keep_hermes".into());
    }
    let svcs = sys::enum_services();
    let has_svc = svcs.iter().any(|s| {
        s.name.eq_ignore_ascii_case("ApolloService") || s.name.eq_ignore_ascii_case("sunshine")
    });
    if has_svc
        || has_file(format!("{pf}\\Sunshine\\sunshine.exe"))
        || has_file(format!("{pf}\\Apollo\\sunshine.exe"))
    {
        out.push("keep_streaming".into());
    }
    out
}

// ---------------------------------------------------------------------------
// Regole
// ---------------------------------------------------------------------------
pub fn app_conditional(name: &str) -> bool {
    matches!(name, "msedge" | "nvidia overlay" | "steam" | "sunshine" | "sunshinesvc" | "apollo" | "encoderserver")
}

/// Nome nella lista "chiudi" (motore .ps1 + preset sicuro).
pub fn kill_list_has(name: &str) -> bool {
    rules::KILL_APPS.contains(&name) || crate::preset::SAFE_APPS.contains(&name)
}

/// Pattern dei servizi da fermare (motore .ps1 + preset sicuro).
pub fn stop_service_patterns() -> Vec<&'static str> {
    let mut p: Vec<&'static str> = Vec::new();
    p.extend(rules::STOP_SERVICES.iter());
    p.extend(rules::STOP_SERVICES_EXTRA.iter());
    p.extend(crate::preset::SAFE_SERVICES.iter());
    p
}

/// Nome di servizio previsto dalle liste (stop motore + preset + stream + bench).
pub fn is_known_service_name(name: &str) -> bool {
    is_stream_service(name)
        || stop_service_patterns().iter().any(|p| rules::like(name, p))
        || rules::BENCH_SERVICES.iter().any(|x| x.eq_ignore_ascii_case(name))
}

/// Pulizia minima della configurazione: nomi normalizzati, niente doppioni, niente processi protetti
/// in extra_kill/extra_bench. Restituisce i nomi scartati (per il log/avviso).
pub const MAX_NAMES: usize = 200;
pub const MAX_NAME_LEN: usize = 80;
pub const MAX_CHIPS: usize = 40;

fn clean_name(raw: &str) -> Option<String> {
    let n = norm(raw);
    if n.is_empty() || n.len() > MAX_NAME_LEN {
        return None;
    }
    if !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '+' | '(' | ')' | '&')) {
        return None;
    }
    Some(n)
}

fn clean_service_name(raw: &str) -> Option<String> {
    let n = raw.trim().to_lowercase();
    if n.len() < 3 || n.len() > MAX_NAME_LEN {
        return None;
    }
    if !n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return None;
    }
    Some(n)
}

/// Validazione completa della configurazione: nomi normalizzati e limitati, niente doppioni,
/// niente processi protetti in extra_kill/extra_bench, «Tieni aperto» vince, chip coerenti.
/// Restituisce i nomi scartati.
pub fn sanitize_config(cfg: &mut Config) -> Vec<String> {
    let mut rejected: Vec<String> = Vec::new();
    // kill: scarta sistema e nomi critici; bench: scarta solo i processi di sistema (in Bench
    // i suoi strumenti si chiudono, anche se stanno in DENY_NAMES)
    let clean_list = |list: &[String], hard: bool, rejected: &mut Vec<String>| -> Vec<String> {
        let _ = hard;
        let mut out: Vec<String> = Vec::new();
        for raw in list {
            match clean_name(raw) {
                Some(n) => {
                    let blocked = crate::preset::NEVER_KILL.contains(&n.as_str())
                        || crate::preset::HARD_DENY.contains(&n.as_str());
                    if blocked {
                        rejected.push(n);
                        continue;
                    }
                    if !out.contains(&n) && out.len() < MAX_NAMES {
                        out.push(n);
                    }
                }
                None => rejected.push(raw.clone()),
            }
        }
        out
    };
    let mut rej2: Vec<String> = Vec::new();
    cfg.extra_kill = clean_list(&cfg.extra_kill, true, &mut rejected);
    cfg.extra_bench = clean_list(&cfg.extra_bench, false, &mut rej2);
    rejected.extend(rej2);
    // extra_keep: nomi normalizzati (un nome protetto qui non serve, ma non e' un errore)
    let mut keep: Vec<String> = Vec::new();
    for raw in cfg.extra_keep.iter() {
        if let Some(n) = clean_name(raw) {
            if !keep.contains(&n) && keep.len() < MAX_NAMES {
                keep.push(n);
            }
        }
    }
    cfg.extra_keep = keep;
    // servizi da tenere attivi
    let mut keep_svc: Vec<String> = Vec::new();
    for raw in cfg.extra_keep_svc.iter() {
        if let Some(n) = clean_service_name(raw) {
            if !keep_svc.contains(&n) && keep_svc.len() < MAX_NAMES {
                keep_svc.push(n);
            }
        }
    }
    cfg.extra_keep_svc = keep_svc;
    // «Tieni aperto» vince su Bench e su Chiudi; niente doppioni in Bench
    cfg.extra_kill.retain(|k| !cfg.extra_keep.contains(k));
    let keep_set = cfg.extra_keep.clone();
    let mut bench_clean: Vec<String> = Vec::new();
    for b in cfg.extra_bench.iter() {
        if !keep_set.contains(b) && !bench_clean.contains(b) {
            bench_clean.push(b.clone());
        }
    }
    cfg.extra_bench = bench_clean;
    // chip: azione ammessa (kill|keep) e nome presente in almeno una lista
    let kill = cfg.extra_kill.clone();
    let keep2 = cfg.extra_keep.clone();
    cfg.chips.retain(|c| {
        if c.action != "kill" && c.action != "keep" {
            return false;
        }
        let n = match clean_name(&c.name) {
            Some(x) => x,
            None => return false,
        };
        (c.action == "keep" && keep2.contains(&n)) || (c.action == "kill" && kill.contains(&n))
    });
    for c in cfg.chips.iter_mut() {
        c.name = norm(&c.name);
    }
    cfg.chips.sort_by(|a, b| a.name.cmp(&b.name));
    cfg.chips.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    cfg.chips.truncate(MAX_CHIPS);
    cfg.lang = if cfg.lang.to_lowercase().starts_with("en") { "en".into() } else { "it".into() };
    rejected
}

/// Servizio dell'host di streaming (Apollo/Sunshine): fermato solo se keep_streaming = false.
pub fn is_stream_service(name: &str) -> bool {
    name.eq_ignore_ascii_case("ApolloService") || name.eq_ignore_ascii_case("sunshine")
}

pub fn app_target(name: &str, flags: &Flags, cfg: &Config) -> bool {
    if kill_list_has(name) || cfg.extra_kill.iter().any(|x| x == name) {
        return true;
    }
    match name {
        "msedge" => !flags.keep_edge,
        "nvidia overlay" => !flags.keep_overlay,
        "steam" => flags.kill_steam,
        "sunshine" | "sunshinesvc" | "apollo" | "encoderserver" => !flags.keep_streaming,
        _ => false,
    }
}

/// Nome marcato come "Bench": lista integrata (strumenti di misura) oppure scelto dall'utente in Advanced.
pub fn is_bench_name(name: &str, cfg: &Config) -> bool {
    rules::BENCH_TARGETS.contains(&name) || cfg.extra_bench.iter().any(|x| x == name)
}

pub fn is_denied(name: &str, cfg: &Config, bench: bool) -> bool {
    // 1) MAI: processi di sistema e critici non sono derogabili da nessuna regola ne' modalita'
    if crate::preset::NEVER_KILL.contains(&name) {
        return true;
    }
    // 2) "Tieni aperto" vince sempre, anche in Bench
    if cfg.extra_keep.iter().any(|x| x == name) {
        return true;
    }
    // 3) nomi critici (shell, sicurezza, Einherjar): nemmeno Bench o extra_kill li scavallano
    if crate::preset::HARD_DENY.contains(&name) {
        return true;
    }
    // 4) marcato Bench (BENCH_TARGETS o extra_bench): chiudibile solo in Bench
    if bench && is_bench_name(name, cfg) {
        return false;
    }
    // 5) regola utente esplicita: puo' chiudere utility di monitoraggio/overlay
    if cfg.extra_kill.iter().any(|x| x == name) {
        return false;
    }
    // 6) protetti di default (DENY_NAMES)
    if rules::DENY_NAMES.contains(&name) {
        return true;
    }
    false
}

pub fn clean_cmd(name: &str, cmd: &str) -> String {
    let low = cmd.to_lowercase();
    if low.contains("--type=") || low.contains("--utility-sub-type") || low.contains("--gpu-process") {
        return String::new();
    }
    if matches!(name, "snippingtool" | "javaw" | "msedge" | "telegram") {
        return String::new();
    }
    cmd.to_string()
}

fn restart_ok(name: &str, exe: &str) -> bool {
    if exe.is_empty() {
        return false;
    }
    let low = exe.to_lowercase();
    if low.starts_with("c:\\windows\\") {
        return false;
    }
    if low.contains("\\appdata\\local\\hermes\\") {
        return false;
    }
    if rules::NO_RESTART.contains(&name) {
        return false;
    }
    true
}

/// Classifica un nome e restituisce anche il motivo (codice i18n) della decisione.
/// Motivi: bench-user, bench-list, keep-user, kill-user, deny-list, kill-list, cond-flag,
/// no-restart, known, new.
pub fn classify_one(name: &str, flags: &Flags, cfg: &Config) -> (String, &'static str) {
    if cfg.extra_bench.iter().any(|x| x == name) {
        return ("bench".into(), "bench-user");
    }
    if rules::BENCH_TARGETS.contains(&name) {
        return ("bench".into(), "bench-list");
    }
    if cfg.extra_keep.iter().any(|x| x == name) {
        return ("keep".into(), "keep-user");
    }
    if cfg.extra_kill.iter().any(|x| x == name) {
        return ("kill".into(), "kill-user");
    }
    if rules::DENY_NAMES.contains(&name) || crate::preset::NEVER_KILL.contains(&name) || crate::preset::HARD_DENY.contains(&name) {
        return ("keep".into(), "deny-list");
    }
    if kill_list_has(name) {
        return ("kill".into(), "kill-list");
    }
    if app_conditional(name) {
        return ("cond".into(), "cond-flag");
    }
    if rules::NO_RESTART.contains(&name) {
        return ("managed".into(), "no-restart");
    }
    const KNOWN: &[&str] = &[
        "hermes", "runtimebroker", "taskmgr", "svchost", "powershell", "cmd", "conhost", "explorer", "dwm",
        "steamwebhelper", "uplaywebcore", "upc", "ubisoftconnect", "steam", "discord",
        "msedgewebview2",
    ];
    if KNOWN.contains(&name) {
        return ("keep".into(), "known");
    }
    ("new".into(), "new")
}

pub fn class_of(name: &str, flags: &Flags, cfg: &Config) -> String {
    classify_one(name, flags, cfg).0
}

#[derive(Clone, Serialize)]
pub struct ClassRow {
    pub name: String,
    pub class: String,
    /// codice del motivo: bench-user, bench-list, keep-user, kill-user, deny-list, kill-list, cond-flag,
    /// no-restart, known, new
    pub reason: String,
    pub count: u32,
    pub mb: u64,
    pub path: String,
    /// «cosa fa» in chiaro (IT / EN): dizionario integrato, altrimenti descrizione dell'exe
    pub desc_it: String,
    pub desc_en: String,
}

// ---------------------------------------------------------------------------
// Anteprima: cosa verrebbe chiuso adesso con queste regole (per la conferma in UI)
// ---------------------------------------------------------------------------
#[derive(Clone, Serialize)]
pub struct PlanItem {
    pub kind: String,
    pub name: String,
    pub count: u32,
    pub mb: u64,
    pub reason: String,
}

#[derive(Clone, Serialize)]
pub struct Preview {
    pub mode: String,
    /// motivi/azioni per la UI
    pub apps: Vec<PlanItem>,
    pub services: Vec<PlanItem>,
    pub docker: bool,
    pub wsl: bool,
    pub hermes: bool,
    /// Streaming Guard attivo in questo momento: il host di streaming resta aperto
    pub guard_active: bool,
    pub total_mb: u64,
    pub total_count: u32,
}

/// Un processo verrebbe chiuso in questa modalita'? (stessa logica di kill()/phase_bench)
pub fn would_kill(name: &str, flags: &Flags, cfg: &Config, bench: bool) -> bool {
    if is_denied(name, cfg, bench) {
        return false;
    }
    // i marcati Bench (utente o lista) in Gaming vengono saltati
    if !bench && is_bench_name(name, cfg) && !app_target(name, flags, cfg) {
        return false;
    }
    if app_target(name, flags, cfg) {
        return true;
    }
    if bench && is_bench_name(name, cfg) {
        return true;
    }
    false
}

pub fn preview(mode: Mode, flags: &Flags, cfg: &Config) -> Preview {
    let bench = matches!(mode, Mode::Bench);
    let snap = snapshot();
    let guard = guard_active(cfg);
    let rows = group_rows(&snap, sys::current_session(), flags, cfg);
    let mut apps: Vec<PlanItem> = Vec::new();
    let mut total_mb = 0u64;
    let mut total_count = 0u32;
    for r in rows.iter() {
        if guard && is_stream_proc(&r.name) {
            continue;
        }
        if would_kill(&r.name, flags, cfg, bench) {
            let (_, reason) = classify_one(&r.name, flags, cfg);
            total_mb += r.mb;
            total_count += r.count;
            apps.push(PlanItem { kind: "app".into(), name: r.name.clone(), count: r.count, mb: r.mb, reason: reason.to_string() });
        } else if r.name == "javaw" {
            // javaw: solo quello di MonitorSoftware viene chiuso (come in phase_apps)
            let j: Vec<&ProcInfo> = snap.iter().filter(|p| p.name == "javaw" && p.cmd.to_lowercase().contains("monitorsoftware")).collect();
            if !j.is_empty() && !is_denied("javaw", cfg, bench) {
                let mb: f64 = j.iter().map(|p| p.mem_mb).sum();
                total_mb += mb.round() as u64;
                total_count += j.len() as u32;
                apps.push(PlanItem { kind: "app".into(), name: "javaw".into(), count: j.len() as u32, mb: mb.round() as u64, reason: "kill-list".into() });
            }
        }
    }
    apps.sort_by(|a, b| b.mb.cmp(&a.mb));
    let services: Vec<PlanItem> = service_plan(bench, flags, cfg)
        .into_iter()
        .filter(|n| !(guard && is_stream_service(n)))
        .map(|n| PlanItem { kind: "service".into(), name: n, count: 1, mb: 0, reason: "service-plan".into() })
        .collect();
    let docker = flags.kill_docker && snap.iter().any(|p| p.name == "docker desktop" || p.name == "com.docker.backend");
    let wsl = flags.kill_wsl && snap.iter().any(|p| matches!(p.name.as_str(), "vmmemwsl" | "wslhost" | "wslrelay" | "msrdc" | "wsl"));
    let hermes = !flags.keep_hermes
        && snap.iter().any(|p| p.name == "hermes" || p.cmd.contains("hermes_cli.main gateway"));
    Preview { mode: if bench { "bench".into() } else { "gaming".into() }, apps, services, docker, wsl, hermes, guard_active: guard, total_mb, total_count }
}

pub fn classify(flags: &Flags, cfg: &Config) -> Vec<ClassRow> {
    let snap = snapshot();
    group_rows(&snap, sys::current_session(), flags, cfg)
}

/// Descrizione «cosa fa» di un programma: dizionario integrato, altrimenti risorse di versione dell'exe.
pub fn program_desc(name: &str, path: &str) -> (String, String) {
    if let Some((it, en)) = crate::desc::program(name) {
        return (it.to_string(), en.to_string());
    }
    match sys::file_description(path) {
        Some(d) => (d.clone(), d),
        None => (String::new(), String::new()),
    }
}

fn group_rows(snap: &[ProcInfo], session: u32, flags: &Flags, cfg: &Config) -> Vec<ClassRow> {
    let mut map: HashMap<String, (u32, f64, String)> = HashMap::new();
    for p in snap.iter().filter(|p| p.session == session) {
        let e = map.entry(p.name.clone()).or_insert((0, 0.0, p.exe.clone()));
        e.0 += 1;
        e.1 += p.mem_mb;
        if e.2.is_empty() {
            e.2 = p.exe.clone();
        }
    }
    let mut rows: Vec<ClassRow> = map
        .into_iter()
        .map(|(name, (count, mb, path))| {
            let (class, reason) = classify_one(&name, flags, cfg);
            let (desc_it, desc_en) = program_desc(&name, &path);
            ClassRow { name, class, reason: reason.to_string(), count, mb: mb.round() as u64, path, desc_it, desc_en }
        })
        .collect();
    rows.sort_by(|a, b| b.mb.cmp(&a.mb));
    rows
}


/// Nomi dei servizi che verrebbero fermati (per la UI / anteprima).
pub fn service_plan(bench: bool, flags: &Flags, cfg: &Config) -> Vec<String> {
    let svcs = sys::enum_services();
    let mut patterns: Vec<&str> = stop_service_patterns();
    if bench {
        patterns.extend(rules::BENCH_SERVICES.iter());
    }
    let mut out = Vec::new();
    for s in svcs.iter().filter(|s| s.running) {
        let matched = is_stream_service(&s.name)
            || patterns.iter().any(|pat| rules::like(&s.name, pat) || rules::like(&s.display, pat));
        if !matched {
            continue;
        }
        if is_stream_service(&s.name) && flags.keep_streaming {
            continue;
        }
        if cfg.extra_keep_svc.iter().any(|x| x.eq_ignore_ascii_case(&s.name)) {
            continue;
        }
        let bench_svc = bench && rules::BENCH_SERVICES.contains(&s.name.as_str());
        if !bench_svc && rules::service_protected(&s.name.to_lowercase()) {
            continue;
        }
        out.push(s.name.clone());
    }
    out
}

// Tabella servizi per la scheda Advanced -> Servizi.
#[derive(Clone, Serialize)]
pub struct SvcRow {
    pub name: String,
    pub display: String,
    pub running: bool,
    pub kept: bool,
    pub bench: bool,
    pub pid: u32,
    pub mb: f64,
    pub shared: bool,
    /// «cosa fa» in chiaro (IT / EN) dal dizionario integrato; vuoto = nessuna voce
    pub desc_it: String,
    pub desc_en: String,
}

pub fn service_rows(cfg: &Config) -> Vec<SvcRow> {
    let pats = stop_service_patterns();
    let svcs = sys::enum_services();
    // RAM del processo che ospita il servizio + quanti servizi condividono lo stesso PID
    let mut mem_by_pid: std::collections::HashMap<u32, f64> = std::collections::HashMap::new();
    for p in snapshot().iter() {
        mem_by_pid.entry(p.pid).or_insert(p.mem_mb);
    }
    let mut count_by_pid: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    for s in svcs.iter() {
        if s.pid != 0 {
            *count_by_pid.entry(s.pid).or_insert(0) += 1;
        }
    }
    let mut out: Vec<SvcRow> = Vec::new();
    for s in svcs.iter() {
        let matched = is_stream_service(&s.name)
            || pats.iter().any(|pat| rules::like(&s.name, pat) || rules::like(&s.display, pat));
        if !matched {
            continue;
        }
        let bench = rules::BENCH_SERVICES.iter().any(|x| x.eq_ignore_ascii_case(&s.name));
        if !bench && rules::service_protected(&s.name.to_lowercase()) {
            continue;
        }
        let mb = if s.running { *mem_by_pid.get(&s.pid).unwrap_or(&0.0) } else { 0.0 };
        let (desc_it, desc_en) = match crate::desc::service(&s.name) {
            Some((it, en)) => (it.to_string(), en.to_string()),
            None => match crate::desc::service(&s.display) {
                Some((it, en)) => (it.to_string(), en.to_string()),
                None => (String::new(), String::new()),
            },
        };
        out.push(SvcRow {
            name: s.name.clone(),
            display: s.display.clone(),
            running: s.running,
            kept: cfg.extra_keep_svc.iter().any(|x| x.eq_ignore_ascii_case(&s.name)),
            bench,
            pid: s.pid,
            mb,
            shared: count_by_pid.get(&s.pid).copied().unwrap_or(0) > 1,
            desc_it,
            desc_en,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

// ---------------------------------------------------------------------------
// Eventi e log
// ---------------------------------------------------------------------------
#[derive(Clone, Serialize)]
pub struct Ev {
    pub phase: String,
    pub pct: u32,
    pub current: String,
    pub elapsed: u64,
    pub line: Option<String>,
}

pub struct Log {
    pub path: PathBuf,
    pub lines: Vec<String>,
    pub enabled: bool,
}

/// Maschera i segreti in una command line: valori dopo flag sensibili, KEY=VAL,
/// credenziali negli URL e token Bearer. Non tocca i percorsi normali.
pub fn redact_cmd(cmd: &str) -> String {
    let mut s = cmd.to_string();
    // credenziali in URL: scheme://user:pass@host -> scheme://***@host
    let mut out = String::new();
    let mut rest = s.as_str();
    while let Some(i) = rest.find("://") {
        let (head, tail) = rest.split_at(i + 3);
        out.push_str(head);
        if let Some(at) = tail.find('@') {
            let auth = &tail[..at];
            if auth.contains(':') && !auth.contains('/') {
                out.push_str("***");
                rest = &tail[at..];
                continue;
            }
        }
        rest = tail;
    }
    out.push_str(rest);
    s = out;
    // Bearer/Basic <token>
    let low = s.to_lowercase();
    for scheme in ["bearer ", "basic "] {
        if let Some(i) = low.find(scheme) {
            let start = i + scheme.len();
            let end = s[start..].find(char::is_whitespace).map(|x| start + x).unwrap_or(s.len());
            if end > start {
                s.replace_range(start..end, "***");
            }
        }
    }
    // flag --password X / --token=X / -p X ecc.
    let tokens: Vec<&str> = s.split(' ').collect();
    let mut rebuilt: Vec<String> = Vec::with_capacity(tokens.len());
    let mut mask_next = false;
    for tok in tokens {
        if mask_next {
            rebuilt.push("***".into());
            mask_next = false;
            continue;
        }
        let tl = tok.to_lowercase();
        let is_sensitive = ["password", "passwd", "pwd", "token", "secret", "apikey", "api_key", "api-key", "access_key", "auth", "credential", "session", "cookie", "private_key"];
        let bare = tl.trim_start_matches('-').split('=').next().unwrap_or("");
        if tl.contains('=') && is_sensitive.iter().any(|k| bare == *k || bare.ends_with(k)) {
            let name = tok.split('=').next().unwrap_or("");
            rebuilt.push(format!("{}=***", name));
            continue;
        }
        if tl.starts_with('-') && is_sensitive.iter().any(|k| bare == *k || bare.ends_with(k)) {
            rebuilt.push(tok.to_string());
            mask_next = true;
            continue;
        }
        rebuilt.push(tok.to_string());
    }
    rebuilt.join(" ")
}

/// Rotazione log: elimina i *.jsonl piu' vecchi di max_age_days e, se il totale supera max_bytes,
/// elimina i piu' vecchi fino a rientrare. Restituisce quanti file ha rimosso.
pub fn prune_logs_in(dir: &Path, max_age_days: u64, max_bytes: u64) -> usize {
    let now = std::time::SystemTime::now();
    let max_age = Duration::from_secs(max_age_days * 86400);
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
    let mut removed = 0usize;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if !name.ends_with(".jsonl") {
                continue;
            }
            if let Ok(md) = e.metadata() {
                let m = md.modified().unwrap_or(now);
                if now.duration_since(m).map(|d| d > max_age).unwrap_or(false) {
                    if fs::remove_file(&p).is_ok() {
                        removed += 1;
                    }
                    continue;
                }
                files.push((m, md.len(), p));
            }
        }
    }
    let mut total: u64 = files.iter().map(|x| x.1).sum();
    files.sort_by_key(|x| x.0);
    for (_, len, p) in files.into_iter() {
        if total <= max_bytes {
            break;
        }
        if fs::remove_file(&p).is_ok() {
            removed += 1;
            total = total.saturating_sub(len);
        }
    }
    removed
}

/// Rotazione dei log del profilo: 30 giorni, 10 MB totali.
pub fn prune_logs() -> usize {
    prune_logs_in(&log_dir(), 30, 10 * 1024 * 1024)
}
impl Log {
    pub fn new(prefix: &str, enabled: bool) -> Log {
        let _ = fs::create_dir_all(log_dir());
        let path = log_dir().join(format!("{}-{}.jsonl", prefix, stamp()));
        Log { path, lines: Vec::new(), enabled }
    }
    pub fn push(&mut self, v: serde_json::Value) {
        if self.enabled {
            self.lines.push(v.to_string());
        }
    }
    pub fn flush(&self) {
        if self.enabled && !self.lines.is_empty() {
            let _ = fs::write(&self.path, self.lines.join("\n") + "\n");
        }
    }
    pub fn append(&self, v: serde_json::Value) {
        if self.enabled {
            use std::io::Write;
            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&self.path) {
                let _ = writeln!(f, "{}", v);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    Gaming,
    Bench,
}

pub struct Runner<'a> {
    pub mode: Mode,
    pub flags: Flags,
    pub cfg: Config,
    pub dry_run: bool,
    pub cb: &'a dyn Fn(Ev),
    pub t0: Instant,
    pub killed: u32,
    pub freed_mb: f64,
    pub stopped_svcs: u32,
    pub state: State,
    pub log: Log,
    pub chain: HashSet<u32>,
    pub dead: HashSet<u32>,
    pub save_err: bool,
    /// nomi (lowercase) esclusi per questa singola corsa dalla conferma in UI
    pub exclude: HashSet<String>,
    pub changed: u32,
    pub failed: u32,
    pub excluded: u32,
    pub svc_failed: u32,
    /// processi gia' chiusi da soli tra la lettura e l'azione (non sono fallimenti)
    pub gone: u32,
    /// Streaming Guard attivo: il host di streaming non si tocca
    pub guard: bool,
}

/// Effetto di un esito di terminate_verified sul riepilogo.
#[derive(Debug, PartialEq, Eq)]
pub enum KillEffect {
    Closed,
    Changed,
    /// gia' sparito tra lettura e azione: chiuso, non fallito
    Gone,
    Failed(&'static str),
}
pub fn kill_effect(o: &sys::KillOutcome) -> KillEffect {
    match o {
        sys::KillOutcome::Killed => KillEffect::Closed,
        sys::KillOutcome::TargetChanged => KillEffect::Changed,
        sys::KillOutcome::NotFound => KillEffect::Gone,
        other => KillEffect::Failed(other.code()),
    }
}

impl<'a> Runner<'a> {
    pub fn bench(&self) -> bool {
        self.mode == Mode::Bench
    }
    pub fn emit(&self, phase: &str, pct: u32, current: &str) {
        (self.cb)(Ev {
            phase: phase.into(),
            pct,
            current: current.into(),
            elapsed: self.t0.elapsed().as_secs(),
            line: None,
        });
    }
    pub fn say(&mut self, msg: &str, phase: &str, pct: u32) {
        let elapsed = self.t0.elapsed().as_secs();
        (self.cb)(Ev { phase: phase.into(), pct, current: msg.into(), elapsed, line: Some(msg.into()) });
    }
    /// Processi da non toccare mai: noi stessi, i nostri antenati e i nostri
    /// discendenti (i processi WebView2 della nostra finestra!).
    /// Salva subito lo stato su disco dopo ogni azione, cosi' un'interruzione non perde nulla.
    fn checkpoint(&mut self) {
        if self.dry_run {
            return;
        }
        if let Err(e) = save_state(&self.state) {
            if !self.save_err {
                self.save_err = true;
                self.log.push(serde_json::json!({"t":"state-fail","error":e}));
            }
        }
    }

    /// Vero se l'app scelta dall'utente va lasciata fuori dal ripristino automatico.
    fn self_chain(snap: &[ProcInfo]) -> HashSet<u32> {
        let mut chain = HashSet::new();
        let map: HashMap<u32, u32> = snap.iter().map(|p| (p.pid, p.ppid)).collect();
        let me = std::process::id();
        let mut cur = me;
        for _ in 0..64 {
            if !chain.insert(cur) {
                break;
            }
            match map.get(&cur) {
                Some(pp) if *pp != 0 => cur = *pp,
                _ => break,
            }
        }
        // discendenti (BFS sui figli)
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        for p in snap {
            children.entry(p.ppid).or_default().push(p.pid);
        }
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(me);
        while let Some(id) = queue.pop_front() {
            if let Some(kids) = children.get(&id) {
                for k in kids {
                    if chain.insert(*k) {
                        queue.push_back(*k);
                    }
                }
            }
        }
        chain
    }

    /// WebView2 della nostra stessa finestra: restano vivi anche se il padre cambia.
    fn is_own_webview(p: &ProcInfo) -> bool {
        p.name == "msedgewebview2" && p.cmd.to_lowercase().contains("einherjar")
    }

    fn log_kill(&mut self, p: &ProcInfo, mode: &str) {
        let restart = restart_ok(&p.name, &p.exe)
            && (kill_list_has(&p.name)
                || self.cfg.extra_kill.iter().any(|x| x == &p.name)
                || app_conditional(&p.name)
                || is_bench_name(&p.name, &self.cfg));
        let mut ev = serde_json::json!({
            "t": "kill", "name": p.name, "pid": p.pid, "path": p.exe,
            "ws": (p.mem_mb * 10.0).round() / 10.0, "mode": mode, "restart": restart, "session": p.session,
            "created": p.created
        });
        // la command line completa si scrive solo se l'utente lo chiede, sempre redatta
        if self.cfg.log_cmd {
            ev["cmd"] = serde_json::json!(redact_cmd(&p.cmd));
        }
        self.log.push(ev);
        if restart {
            let exists = self.state.apps.iter().any(|a| a.path.eq_ignore_ascii_case(&p.exe));
            if !exists {
                self.state.apps.push(AppEntry { name: p.name.clone(), path: p.exe.clone(), cmd: clean_cmd(&p.name, &p.cmd) });
                self.checkpoint();
            }
        }
    }

    /// Chiude un processo: ritorna true se e' stato "pianificato/chiuso".
    pub fn kill(&mut self, p: &ProcInfo, mode: &str) -> bool {
        if self.dead.contains(&p.pid) {
            return false;
        }
        if self.exclude.contains(&p.name) {
            self.log.push(serde_json::json!({"t":"skip-excluded","name":p.name,"pid":p.pid}));
            self.excluded += 1;
            return false;
        }
        if self.guard && is_stream_proc(&p.name) {
            self.log.push(serde_json::json!({"t":"skip-guard","name":p.name,"pid":p.pid}));
            return false;
        }
        if is_denied(&p.name, &self.cfg, self.bench()) {
            self.log.push(serde_json::json!({"t":"skip-deny","name":p.name,"pid":p.pid}));
            return false;
        }
        // Marcato Bench dall'utente: si chiude solo in modalita' Bench, mai nel gaming.
        if !self.bench()
            && !rules::BENCH_TARGETS.contains(&p.name.as_str())
            && self.cfg.extra_bench.iter().any(|x| x == &p.name)
        {
            self.log.push(serde_json::json!({"t":"skip-bench","name":p.name,"pid":p.pid}));
            return false;
        }
        if self.chain.contains(&p.pid) || Self::is_own_webview(p) {
            self.log.push(serde_json::json!({"t":"skip-self","name":p.name,"pid":p.pid}));
            return false;
        }
        self.log_kill(p, mode);
        self.dead.insert(p.pid);
        self.killed += 1;
        self.freed_mb += p.mem_mb;
        if self.dry_run {
            return true;
        }
        let mut ok = false;
        let mut changed = false;
        let mut gone = false;
        if mode == "graceful" {
            match sys::close_main_window_verified(p.pid, p.created, &p.exe) {
                sys::CloseOutcome::Posted => {
                    let mut waited = 0;
                    while waited < 15 {
                        // attende la chiusura fino a 1.5 s
                        if !sys::pid_alive(p.pid) {
                            ok = true;
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                        waited += 1;
                    }
                }
                sys::CloseOutcome::TargetChanged => changed = true,
                sys::CloseOutcome::NoWindow => {}
            }
        }
        if !ok && !changed {
            match kill_effect(&sys::terminate_verified(p.pid, p.created, &p.exe)) {
                KillEffect::Closed => ok = true,
                KillEffect::Changed => changed = true,
                // il processo e' sparito tra la lettura e l'azione: chiuso, non fallito
                KillEffect::Gone => {
                    gone = true;
                    self.gone += 1;
                    self.log.push(serde_json::json!({
                        "t":"kill-gone","name":p.name,"pid":p.pid,"mode":mode
                    }));
                }
                KillEffect::Failed(code) => {
                    self.failed += 1;
                    self.log.push(serde_json::json!({
                        "t":"kill-fail","name":p.name,"pid":p.pid,"mode":mode,"reason":code
                    }));
                }
            }
        }
        if changed {
            self.changed += 1;
            // il PID ora e' di un altro processo: non e' un errore di chiusura, si registra a parte
            self.log.push(serde_json::json!({
                "t":"target-changed","name":p.name,"pid":p.pid,"expectedCreated":p.created,"expectedExe":p.exe,"mode":mode
            }));
        }
        if !ok {
            self.dead.remove(&p.pid);
            self.killed = self.killed.saturating_sub(1);
            self.freed_mb -= p.mem_mb;
        }
        let _ = gone;
        ok
    }

    fn tree_pids(root: u32, snap: &[ProcInfo]) -> Vec<u32> {
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        for p in snap {
            children.entry(p.ppid).or_default().push(p.pid);
        }
        let mut out = Vec::new();
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(root);
        while let Some(id) = queue.pop_front() {
            if out.contains(&id) {
                continue;
            }
            out.push(id);
            if let Some(kids) = children.get(&id) {
                for k in kids {
                    queue.push_back(*k);
                }
            }
        }
        out.sort_unstable_by(|a, b| b.cmp(a));
        out
    }

    fn kill_by_name(&mut self, names: &[&str], snap: &[ProcInfo], mode: &str) -> u32 {
        let mut n = 0;
        for p in snap {
            if names.contains(&p.name.as_str()) && self.kill(p, mode) {
                n += 1;
            }
        }
        n
    }

    // ---------------- fasi ----------------
    fn phase_docker(&mut self) {
        if !self.flags.kill_docker {
            self.log.push(serde_json::json!({"t":"docker","skip":"flag"}));
            return;
        }
        if self.exclude.contains("docker") {
            self.log.push(serde_json::json!({"t":"docker","skip":"excluded"}));
            return;
        }
        let snap = snapshot();
        let running = snap.iter().any(|p| p.name == "docker desktop" || p.name == "com.docker.backend");
        self.log.push(serde_json::json!({"t":"docker","was":running}));
        if !running {
            return;
        }
        self.say("[1/6] Docker Desktop: chiusura pulita...", "docker", 2);
        self.state.docker = true;
        self.checkpoint();
        if !self.dry_run {
            // solo il percorso di installazione: mai eseguire un exe arbitrario che si chiama "Docker Desktop"
            let exe = docker_exe();
            if Path::new(&exe).exists() {
                sys::run_hidden(&exe, &["--quit"]);
            } else {
                self.log.push(serde_json::json!({"t":"docker","skip":"exe-not-found"}));
            }
            let mut sec = 0;
            while sec < 25 {
                let alive = snapshot().iter().any(|p| p.name == "com.docker.backend");
                if !alive {
                    break;
                }
                self.emit("docker", 2 + (sec as u32 * 23 / 50), &format!("Clean-up Docker Desktop ({}s)", sec));
                std::thread::sleep(Duration::from_secs(1));
                sec += 1;
            }
            let mut sec2 = 0;
            while sec2 < 8 {
                let alive = snapshot().iter().any(|p| p.name == "docker desktop");
                if !alive {
                    break;
                }
                self.emit("docker", 25 + (sec2 as u32 * 5 / 16), &format!("Uscita Docker Desktop ({}s)", sec2));
                std::thread::sleep(Duration::from_millis(600));
                sec2 += 1;
            }
        }
        let snap2 = snapshot();
        self.kill_by_name(
            &["docker desktop", "com.docker.backend", "com.docker.build", "docker", "docker-agent", "com.docker.proxy", "vpnkit"],
            &snap2,
            "force",
        );
        self.checkpoint();
    }

    fn phase_wsl(&mut self) {
        if !self.flags.kill_wsl {
            self.log.push(serde_json::json!({"t":"wsl","skip":"flag"}));
            return;
        }
        if self.exclude.contains("wsl") {
            self.log.push(serde_json::json!({"t":"wsl","skip":"excluded"}));
            return;
        }
        let snap = snapshot();
        let any = snap.iter().any(|p| matches!(p.name.as_str(), "vmmemwsl" | "wslhost" | "wslrelay" | "msrdc" | "wsl"));
        self.log.push(serde_json::json!({"t":"wsl","was":any}));
        if !any {
            return;
        }
        self.say("[2/6] WSL: shutdown e rilascio RAM...", "wsl", 30);
        self.state.wsl = true;
        self.checkpoint();
        let vm_mb: f64 = snap.iter().filter(|p| p.name.starts_with("vmmem")).map(|p| p.mem_mb).sum();
        self.log.push(serde_json::json!({"t":"wsl","was":true,"vmmemMB":vm_mb.round()}));
        if !self.dry_run {
            sys::run_hidden(&sys::sys_file("wsl.exe"), &["--shutdown"]);
            let mut sec = 0;
            while sec < 12 {
                let alive = snapshot().iter().any(|p| p.name.starts_with("vmmem"));
                if !alive {
                    break;
                }
                self.emit("wsl", 32 + (sec as u32 * 13 / 24), &format!("Spegnimento WSL ({}s)", sec));
                std::thread::sleep(Duration::from_secs(1));
                sec += 1;
            }
        }
        let snap2 = snapshot();
        self.kill_by_name(&["wslhost", "wslrelay", "msrdc", "wsl"], &snap2, "force");
        self.freed_mb += vm_mb;
    }

    fn phase_hermes(&mut self) {
        if self.flags.keep_hermes {
            self.log.push(serde_json::json!({"t":"hermes","killed":false,"reason":"flag"}));
            return;
        }
        if self.exclude.contains("hermes") {
            self.log.push(serde_json::json!({"t":"hermes","killed":false,"reason":"excluded"}));
            return;
        }
        let snap = snapshot();
        let mut roots: Vec<ProcInfo> = snap
            .iter()
            .filter(|p| p.name == "hermes" || (p.cmd.contains("hermes_cli.main gateway")))
            .cloned()
            .collect();
        let hermes_dir = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("hermes\\hermes-agent");
        if roots.is_empty() && !hermes_dir.exists() {
            self.log.push(serde_json::json!({"t":"hermes","killed":false,"reason":"absent"}));
            return;
        }
        self.say("[3/6] Hermes (desktop + MCP + gateway): chiusura...", "hermes", 48);
        let mut desktop = String::new();
        let mut gateway = false;
        for r in &roots {
            if r.cmd.contains("hermes_cli.main gateway") {
                gateway = true;
            }
            if r.name == "hermes" && desktop.is_empty() && !r.exe.is_empty() {
                desktop = r.exe.clone();
            }
        }
        if desktop.is_empty() {
            let p = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
                .join("hermes\\hermes-agent\\apps\\desktop\\release\\win-unpacked\\Hermes.exe");
            if p.exists() {
                desktop = p.to_string_lossy().to_string();
            }
        }
        for r in roots.drain(..) {
            let tree = Self::tree_pids(r.pid, &snap);
            for id in tree {
                if let Some(p) = snap.iter().find(|x| x.pid == id) {
                    self.kill(p, "tree");
                }
            }
        }
        let snap2 = snapshot();
        let hd = hermes_dir.to_string_lossy().to_lowercase();
        for p in snap2.iter().filter(|p| {
            p.exe.to_lowercase().contains(&hd) || p.cmd.to_lowercase().contains("hermes") || p.cmd.to_lowercase().contains("youtube-mcp")
        }) {
            self.kill(p, "force");
        }
        self.log.push(serde_json::json!({"t":"hermes","killed":true,"gateway":gateway,"desktopPath":desktop}));
        self.state.hermes = HermesState { killed: true, desktop_path: desktop, gateway };
        self.checkpoint();
    }

    fn phase_apps(&mut self) {
        self.say("[4/6] Applicazioni non necessarie...", "apps", 52);
        let snap = snapshot();
        let cur = sys::current_session();
        let targets: Vec<ProcInfo> = snap.iter().filter(|p| p.session == cur).cloned().collect();
        let total = targets.len().max(1) as u32;
        for (i, p) in targets.iter().enumerate() {
            if (i as u32) % 8 == 0 {
                self.emit("apps", 52 + (i as u32 * 14 / total), &format!("Chiusura {}", p.name));
            }
            if !app_target(&p.name, &self.flags, &self.cfg) {
                continue;
            }
            // javaw: solo quello di MonitorSoftware
            if p.name == "javaw" && !p.cmd.to_lowercase().contains("monitorsoftware") {
                continue;
            }
            let mode = if rules::KILL_GRACEFUL.contains(&p.name.as_str()) { "graceful" } else { "force" };
            if self.kill(p, mode) {
                self.say(&format!("   - {}", p.name), "apps", 52);
            }
        }
        self.log.append(serde_json::json!({"t":"state","kind":"apps"}));
        self.checkpoint();
    }

    fn phase_services(&mut self) {
        self.say("[5/6] Servizi di contorno (temporaneo, non disabilitati)...", "svc", 66);
        let svcs = sys::enum_services();
        let running: Vec<&sys::SvcInfo> = svcs.iter().filter(|s| s.running).collect();
        let total = running.len().max(1) as u32;
        let mut patterns: Vec<&str> = stop_service_patterns();
        if self.bench() {
            patterns.extend(rules::BENCH_SERVICES.iter());
        }
        let mut stopped: Vec<String> = Vec::new();
        // Senza privilegi di amministratore i servizi non si possono fermare: inutile tentare 49 volte.
        if !self.dry_run && !sys::is_admin() {
            let would: usize = running
                .iter()
                .filter(|s| {
                    let m = patterns.iter().any(|pat| rules::like(&s.name, pat) || rules::like(&s.display, pat));
                    m && !(is_stream_service(&s.name) && self.flags.keep_streaming)
                        && !self.cfg.extra_keep_svc.iter().any(|x| x.eq_ignore_ascii_case(&s.name))
                })
                .count();
            self.log.push(serde_json::json!({"t":"svc-skip","reason":"no-admin","would":would}));
            self.say("   - senza amministratore: servizi non fermati", "svc", 68);
            return;
        }
        for (i, s) in running.iter().enumerate() {
            if (i as u32) % 5 == 0 {
                self.emit("svc", 68 + (i as u32 * 22 / total), &format!("Servizio {}", s.name));
            }
            let matched = is_stream_service(&s.name)
                || patterns.iter().any(|pat| rules::like(&s.name, pat) || rules::like(&s.display, pat));
            if !matched {
                continue;
            }
            if self.cfg.extra_keep_svc.iter().any(|x| x.eq_ignore_ascii_case(&s.name)) {
                self.log.push(serde_json::json!({"t":"svc-keep","name":s.name}));
                continue;
            }
            if self.exclude.contains(&s.name.to_lowercase()) {
                self.log.push(serde_json::json!({"t":"svc-excluded","name":s.name}));
                self.excluded += 1;
                continue;
            }
            if is_stream_service(&s.name) && (self.flags.keep_streaming || self.guard) {
                self.log.push(serde_json::json!({"t":"svc-keep","name":s.name,"reason":if self.guard {"stream-guard"} else {"flag"}}));
                continue;
            }
            let bench_svc = self.bench() && rules::BENCH_SERVICES.contains(&s.name.as_str());
            if !bench_svc && rules::service_protected(&s.name.to_lowercase()) {
                continue;
            }
            self.log.push(serde_json::json!({"t":"svc","name":s.name,"display":s.display,"action":"stop"}));
            self.say(&format!("   - servizio {}", s.name), "svc", 66);
            let outcome = if self.dry_run {
                sys::StopOutcome::Stopped
            } else {
                sys::service_stop_ex(&s.name, 4000)
            };
            self.log.push(serde_json::json!({"t":"svc-result","name":s.name,"outcome":outcome.code()}));
            if outcome.is_ok() {
                if !self.state.services.iter().any(|x| x == &s.name) {
                    self.state.services.push(s.name.clone());
                }
                self.checkpoint();
                stopped.push(s.name.clone());
                self.stopped_svcs += 1;
            } else {
                self.svc_failed += 1;
                self.log.push(serde_json::json!({"t":"svc-fail","name":s.name,"reason":outcome.code()}));
            }
        }
        let _ = stopped;
    }

    fn phase_bench(&mut self) {
        if !self.bench() {
            return;
        }
        let marked = self.cfg.extra_bench.len();
        self.say(
            &format!("[5b] BENCH: strumenti di misura (Aquasuite, HWiNFO, Afterburner/RTSS, PresentMon, GameInput...) + {} marcati Bench...", marked),
            "bench",
            88,
        );
        let mut bench_names: Vec<String> = rules::BENCH_TARGETS.iter().map(|s| s.to_string()).collect();
        bench_names.extend(self.cfg.extra_bench.iter().cloned());
        let targets: Vec<ProcInfo> = snapshot()
            .into_iter()
            .filter(|p| bench_names.iter().any(|n| n == &p.name))
            .collect();
        for p in targets.iter() {
            if self.kill(p, "bench") {
                self.say(&format!("   - {}", p.name), "bench", 88);
            }
        }
        self.state.bench = true;
        self.checkpoint();
    }

    fn phase_second_pass(&mut self) {
        self.say("[6/6] Verifica e seconda passata...", "final", 92);
        if self.dry_run {
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
        let snap = snapshot();
        let cur = sys::current_session();
        for p in snap.iter().filter(|p| p.session == cur) {
            if !app_target(&p.name, &self.flags, &self.cfg) {
                continue;
            }
            if p.name == "javaw" && !p.cmd.to_lowercase().contains("monitorsoftware") {
                continue;
            }
            if self.kill(p, "force2") {
                self.say(&format!("   - {}", p.name), "final", 92);
            }
        }
    }
}

#[derive(Clone, Serialize, Default)]
pub struct Summary {
    pub mode: String,
    pub dry_run: bool,
    pub before_count: usize,
    pub after_count: usize,
    pub before_free_mb: u64,
    pub after_free_mb: u64,
    pub killed: u32,
    pub freed_mb: u64,
    pub services: u32,
    pub elapsed_s: u64,
    pub log_path: String,
    pub survivors: Vec<ClassRow>,
    pub admin: bool,
    /// processi il cui PID era gia' di un altro processo (nessun kill)
    pub changed: u32,
    /// chiusure fallite davvero (access denied, errori)
    pub failed: u32,
    /// voci escluse per questa corsa (dalla conferma)
    pub excluded: u32,
    /// servizi che non si sono fermati
    pub svc_failed: u32,
    /// processi gia' chiusi da soli tra la lettura e l'azione (non sono fallimenti)
    pub gone: u32,
    /// Streaming Guard attivo durante la corsa (host di streaming protetto)
    pub stream_guard: bool,
    /// VRAM della GPU in MB (0 se nvidia-smi non disponibile)
    pub vram_total_mb: u64,
    pub vram_free_before_mb: u64,
    pub vram_free_after_mb: u64,
    /// corsa Bench precedente (solo per mode=bench, non dry-run): per il confronto before/after
    pub bench_prev: Option<BenchRun>,
}

pub fn run(mode: Mode, flags: &Flags, cfg: &Config, dry_run: bool, exclude: &[String], cb: &dyn Fn(Ev)) -> Result<Summary, String> {
    // un solo run/ripristino alla volta, anche fra GUI e CLI
    let _lock = if dry_run { None } else { Some(crate::lock::Lock::acquire()?) };
    let t0 = Instant::now();
    cb(Ev { phase: "init".into(), pct: 1, current: "Scansione processi...".into(), elapsed: 0, line: Some("Avvio scansione processi...".into()) });
    let snap0 = snapshot();
    let before = stats(snap0.len());
    let vram0 = sys::gpu_mem();
    let guard = guard_active(cfg);
    let stream = if cfg.stream_guard { Some(stream_status()) } else { None };
    prune_logs();
    let log = Log::new(if dry_run { "dryrun" } else { "run" }, true);
    let mut prev = load_state();
    if !prev.active {
        prev = State::default();
        prev.since = now_iso();
    }
    prev.partial = false;
    let log_path = log.path.to_string_lossy().to_string();
    let mut r = Runner {
        mode,
        flags: flags.clone(),
        cfg: cfg.clone(),
        dry_run,
        cb,
        t0,
        killed: 0,
        freed_mb: 0.0,
        stopped_svcs: 0,
        state: prev,
        log,
        chain: Runner::self_chain(&snap0),
        dead: HashSet::new(),
        save_err: false,
        exclude: exclude.iter().map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect(),
        changed: 0,
        failed: 0,
        excluded: 0,
        svc_failed: 0,
        gone: 0,
        guard,
    };
    let is_admin = sys::is_admin();
    r.log.push(serde_json::json!({"t":"admin","admin":is_admin}));
    if !is_admin && !dry_run {
        r.log.push(serde_json::json!({"t":"no-admin"}));
        r.say("   - ATTENZIONE: senza privilegi di amministratore i servizi non vengono fermati", "init", 2);
    }
    r.log.push(serde_json::json!({
        "t":"header","ts":now_iso(),"bench":r.bench(),"dryrun":dry_run,"admin":is_admin,
        "before":{"count":before.count,"freeMB":before.free_mb,"totalMB":before.total_mb,
                  "vramFreeMB":vram0.map(|v| v.2).unwrap_or(0),"vramTotalMB":vram0.map(|v| v.0).unwrap_or(0)},
        "streamGuard":guard
    }));
    r.log.push(serde_json::json!({
        "t":"stream-guard","active":guard,"configured":cfg.stream_guard,
        "host":stream.as_ref().map(|s| s.host.clone()).unwrap_or_default(),
        "hostRunning":stream.as_ref().map(|s| s.host_running).unwrap_or(false),
        "clientConnected":stream.as_ref().map(|s| s.client_connected).unwrap_or(false)
    }));
    if guard {
        r.say("   - Streaming Guard attivo: il host di streaming resta aperto (client collegato)", "init", 3);
    }
    if matches!(mode, Mode::Bench) {
        r.state.bench = true;
    }
    r.phase_docker();
    r.phase_wsl();
    r.phase_hermes();
    r.phase_apps();
    r.phase_services();
    r.phase_bench();
    r.phase_second_pass();
    r.emit("final", 96, "Riepilogo");

    let snap1 = snapshot();
    let after = stats(snap1.len());
    let vram1 = sys::gpu_mem();
    let survivors = group_rows(&snap1, sys::current_session(), flags, cfg).into_iter().take(8).collect::<Vec<_>>();
    let elapsed = r.t0.elapsed().as_secs();
    r.log.push(serde_json::json!({
        "t":"summary","after":{"count":after.count,"freeMB":after.free_mb},"killedCount":r.killed,
        "killedMB":r.freed_mb.round(),"dryrun":dry_run,"bench":r.bench(),"elapsed":elapsed
    }));
    if !dry_run {
        r.state.active = true;
        r.checkpoint();
    }
    // cronologia bench: l'ultima corsa serve da confronto per quella nuova
    let mut bench_prev: Option<BenchRun> = None;
    if r.bench() && !dry_run {
        let mut h = load_bench_history();
        bench_prev = h.last().cloned();
        h.push(BenchRun {
            ts: now_iso(),
            before_free_mb: before.free_mb,
            after_free_mb: after.free_mb,
            vram_total_mb: vram0.map(|v| v.0).unwrap_or(0),
            vram_free_before_mb: vram0.map(|v| v.2).unwrap_or(0),
            vram_free_after_mb: vram1.map(|v| v.2).unwrap_or(0),
            before_count: before.count,
            after_count: after.count,
            killed: r.killed,
            freed_mb: r.freed_mb.round() as u64,
            elapsed_s: elapsed,
        });
        let h = trim_bench_history(h);
        if let Err(e) = save_bench_history(&h) {
            r.log.push(serde_json::json!({"t":"bench-history-fail","error":e}));
        }
    }
    r.log.flush();
    r.emit("done", 100, "Completato");
    Ok(Summary {
        mode: if r.bench() { "bench".into() } else { "gaming".into() },
        dry_run,
        before_count: before.count,
        after_count: after.count,
        before_free_mb: before.free_mb,
        after_free_mb: after.free_mb,
        killed: r.killed,
        freed_mb: r.freed_mb.round() as u64,
        services: r.stopped_svcs,
        elapsed_s: elapsed,
        log_path,
        survivors,
        admin: is_admin,
        changed: r.changed,
        failed: r.failed,
        excluded: r.excluded,
        svc_failed: r.svc_failed,
        gone: r.gone,
        stream_guard: guard,
        vram_total_mb: vram0.map(|v| v.0).unwrap_or(0),
        vram_free_before_mb: vram0.map(|v| v.2).unwrap_or(0),
        vram_free_after_mb: vram1.map(|v| v.2).unwrap_or(0),
        bench_prev,
    })
}

// ---------------------------------------------------------------------------
// RESTORE
// ---------------------------------------------------------------------------
#[derive(Clone, Serialize, Default)]
pub struct NoteItem {
    pub name: String,
    /// codice i18n del motivo: not-in-lists, request-start, still-stopped, already-running, docker-missing,
    /// empty, too-long, not-absolute, not-exe, temp-dir, system-dir, hermes, no-restart, missing
    pub code: String,
}

#[derive(Clone, Serialize, Default)]
pub struct RestoreOutcome {
    pub dry_run: bool,
    pub source: String,
    pub services_ok: Vec<String>,
    pub services_warn: Vec<NoteItem>,
    pub apps: Vec<String>,
    pub skipped: Vec<NoteItem>,
    pub hermes: Vec<String>,
    pub docker: bool,
    pub elapsed_s: u64,
    /// true se qualcosa non e' stato ripristinato: lo stato resta attivo per riprovare
    pub partial: bool,
    /// voci ancora da ripristinare (servizi, app, hermes, docker)
    pub remaining: Vec<String>,
}

fn running_names() -> Vec<String> {
    snapshot().iter().map(|p| p.name.clone()).collect()
}

fn strip_args(cmd: &str, path: &str) -> String {
    let c = cmd.trim();
    let p = path.trim();
    let lowc = c.to_lowercase();
    let lowp = p.to_lowercase();
    if lowc.starts_with(&lowp) {
        let rest = c[p.len()..].trim().to_string();
        return rest.trim_matches('"').to_string();
    }
    if lowc.starts_with(&format!("\"{}\"", lowp)) {
        let rest = c[p.len() + 2..].trim().to_string();
        return rest.trim_matches('"').to_string();
    }
    String::new()
}

/// Controlli su una voce di stato prima di riavviarla: percorso assoluto, esistente,
/// eseguibile, fuori dalle cartelle di sistema/temporanee.
fn app_entry_check(a: &AppEntry) -> Result<(), &'static str> {
    let p = a.path.trim();
    if p.is_empty() {
        return Err("empty");
    }
    if p.len() > 260 {
        return Err("too-long");
    }
    let path = Path::new(p);
    if !path.is_absolute() {
        return Err("not-absolute");
    }
    let low = p.to_lowercase();
    if !low.ends_with(".exe") {
        return Err("not-exe");
    }
    if low.contains("\\temp\\") || low.contains("\\tmp\\") {
        return Err("temp-dir");
    }
    if low.starts_with("c:\\windows\\") {
        return Err("system-dir");
    }
    if low.contains("\\appdata\\local\\hermes\\") {
        return Err("hermes");
    }
    if rules::NO_RESTART.contains(&a.name.as_str()) {
        return Err("no-restart");
    }
    if !path.exists() {
        return Err("missing");
    }
    Ok(())
}

pub fn restore(dry_run: bool, cb: &dyn Fn(Ev)) -> Result<RestoreOutcome, String> {
    let _lock = if dry_run { None } else { Some(crate::lock::Lock::acquire()?) };
    let t0 = Instant::now();
    let mut out = RestoreOutcome { dry_run, ..Default::default() };
    prune_logs();
    let mut log = Log::new(if dry_run { "restore-dryrun" } else { "restore" }, true);
    let st = match try_load_state() {
        Ok(s) => s,
        Err(e) => {
            log.push(serde_json::json!({"t":"restore-abort","error":e}));
            log.flush();
            return Err(e);
        }
    };
    log.push(serde_json::json!({"t":"restore-start","dryrun":dry_run,"source":if st.active {"state.json"} else {"none"}}));
    if !st.active {
        out.source = "nessuno stato attivo".into();
        log.flush();
        return Ok(out);
    }
    out.source = format!("state.json (dal {})", st.since);
    let names = running_names();
    let mut still_stopped: Vec<String> = Vec::new();
    // servizi
    let total = st.services.len().max(1) as u32;
    for (i, name) in st.services.iter().enumerate() {
        let _ = cb(Ev {
            phase: "restore".into(),
            pct: 10 + (i as u32 * 50 / total),
            current: format!("servizio {}", name),
            elapsed: t0.elapsed().as_secs(),
            line: None,
        });
        if !is_known_service_name(name) {
            log.push(serde_json::json!({"t":"svc","name":name,"action":"start","ok":false,"reason":"not-in-lists"}));
            out.services_warn.push(NoteItem { name: name.clone(), code: "not-in-lists".into() });
            continue;
        }
        let state = sys::service_state(name);
        if state == 4 {
            continue;
        }
        if dry_run {
            out.services_ok.push(name.clone());
            continue;
        }
        let ok = sys::service_start(name);
        log.push(serde_json::json!({"t":"svc","name":name,"action":"start","ok":ok}));
        if ok {
            out.services_ok.push(name.clone());
        } else {
            let stype = sys::service_start_type(name);
            if stype == 3 {
                // avvio su richiesta: non deve restare acceso, e' normale
                out.services_warn.push(NoteItem { name: name.clone(), code: "request-start".into() });
            } else {
                out.services_warn.push(NoteItem { name: name.clone(), code: "still-stopped".into() });
                still_stopped.push(name.clone());
            }
        }
    }
    // app
    let mut seen: HashSet<String> = HashSet::new();
    let mut failed_apps: Vec<AppEntry> = Vec::new();
    for a in &st.apps {
        let low = a.path.trim().to_lowercase();
        if low.is_empty() || seen.contains(&low) {
            continue;
        }
        seen.insert(low.clone());
        if let Err(code) = app_entry_check(a) {
            log.push(serde_json::json!({"t":"app","name":a.name,"path":a.path,"skip":code}));
            out.skipped.push(NoteItem { name: a.name.clone(), code: code.into() });
            continue;
        }
        let stem = norm(
            Path::new(&a.path)
                .file_stem()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default()
                .as_str(),
        );
        if names.contains(&stem) {
            out.skipped.push(NoteItem { name: a.name.clone(), code: "already-running".into() });
            continue;
        }
        let args = strip_args(&clean_cmd(&a.name, &a.cmd), &a.path);
        if dry_run {
            out.apps.push(a.name.clone());
            continue;
        }
        let started = sys::launch_unelevated(&a.path, &args);
        log.push(serde_json::json!({"t":"app","name":a.name,"path":a.path,"ok":started}));
        if started {
            out.apps.push(a.name.clone());
        } else {
            failed_apps.push(a.clone());
        }
    }
    // docker
    let mut docker_failed = false;
    if st.docker {
        let exe = docker_exe();
        if Path::new(&exe).exists() {
            out.docker = true;
            if !dry_run && !sys::launch_unelevated(&exe, "") {
                docker_failed = true;
            }
        } else {
            out.skipped.push(NoteItem { name: "Docker Desktop".into(), code: "docker-missing".into() });
        }
    }
    // hermes
    let mut hermes_failed = false;
    let snap = snapshot();
    let gw_up = snap.iter().any(|p| p.cmd.contains("hermes_cli.main gateway"));
    if st.hermes.killed {
        let vbs = PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
            .join("Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Hermes_Gateway.vbs");
        let vbs2 = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
            .join("hermes\\gateway-service\\Hermes_Gateway.vbs");
        let vbs = if vbs.exists() { vbs } else { vbs2 };
        if !gw_up && vbs.exists() {
            out.hermes.push("gateway".into());
            if !dry_run {
                // wscript ha bisogno di un argomento (lo script): percorso assoluto, niente shell
                let ok = sys::launch_unelevated(&sys::sys_file("wscript.exe"), &format!("\"{}\"", vbs.to_string_lossy()));
                if !ok {
                    hermes_failed = true;
                }
                std::thread::sleep(Duration::from_secs(3));
            }
        }
        let desktop = if !st.hermes.desktop_path.is_empty() && Path::new(&st.hermes.desktop_path).exists() {
            st.hermes.desktop_path.clone()
        } else {
            PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
                .join("hermes\\hermes-agent\\apps\\desktop\\release\\win-unpacked\\Hermes.exe")
                .to_string_lossy()
                .to_string()
        };
        let desktop_up = names.contains(&"hermes".to_string());
        if !desktop_up && Path::new(&desktop).exists() {
            out.hermes.push("desktop".into());
            if !dry_run && !sys::launch_unelevated(&desktop, "") {
                hermes_failed = true;
            }
        }
    }
    out.elapsed_s = t0.elapsed().as_secs();
    out.remaining = still_stopped.clone();
    out.remaining.extend(failed_apps.iter().map(|a| a.name.clone()));
    if hermes_failed {
        out.remaining.push("hermes".into());
    }
    if docker_failed {
        out.remaining.push("docker".into());
    }
    out.partial = !out.remaining.is_empty();
    log.push(serde_json::json!({"t":"restore-end","ok":out.services_ok.len(),"warn":out.services_warn.len(),"apps":out.apps.len(),"elapsed":out.elapsed_s,"partial":out.partial,"remaining":out.remaining}));
    log.flush();
    if !dry_run {
        let mut done = st.clone();
        if out.partial {
            // qualcosa non e' riuscito: lo stato resta attivo con SOLO le voci mancanti
            done.services = still_stopped;
            done.apps = failed_apps;
            done.hermes = if hermes_failed { st.hermes.clone() } else { HermesState::default() };
            done.docker = st.docker && docker_failed;
            done.wsl = false;
            done.active = true;
            done.partial = true;
        } else {
            done.partial = false;
            done.active = false;
            done.services.clear();
            done.apps.clear();
            done.docker = false;
            done.wsl = false;
            done.hermes = HermesState::default();
            done.bench = false;
        }
        if let Err(e) = save_state(&done) {
            log.push(serde_json::json!({"t":"state-fail","error":e}));
        }
        let msg = if out.partial {
            format!("Ripristino parziale: {}", out.remaining.join(", "))
        } else {
            "Ripristino completato".into()
        };
        let _ = cb(Ev { phase: "restore".into(), pct: 100, current: msg, elapsed: out.elapsed_s, line: None });
    }
    Ok(out)
}

pub fn latest_run_log() -> Option<PathBuf> {
    let dir = log_dir();
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("run-") && n.ends_with(".jsonl") {
                if let Ok(md) = e.metadata() {
                    if let Ok(t) = md.modified() {
                        if best.as_ref().map(|(bt, _)| t > *bt).unwrap_or(true) {
                            best = Some((t, e.path()));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::default()
    }

    #[test]
    fn denylist_non_si_scavalca() {
        for name in ["lsass", "csrss", "winlogon", "services", "smss", "svchost", "dwm", "einherjar", "system"] {
            let mut c = cfg();
            c.extra_kill.push(name.to_string());
            assert!(is_denied(name, &c, false), "{} non deve poter essere chiuso", name);
            assert!(is_denied(name, &c, true), "{} non deve poter essere chiuso nemmeno in bench", name);
        }
    }

    #[test]
    fn extra_keep_vince_su_bench() {
        let mut c = cfg();
        c.extra_keep.push("hwinfo64".to_string());
        assert!(is_denied("hwinfo64", &c, false));
        assert!(is_denied("hwinfo64", &c, true), "Tieni aperto deve vincere anche in Bench");
    }

    #[test]
    fn regola_utente_normale() {
        let mut c = cfg();
        c.extra_kill.push("obs64".to_string());
        assert!(!is_denied("obs64", &c, false));
        let mut c2 = cfg();
        c2.extra_keep.push("obs64".to_string());
        assert!(is_denied("obs64", &c2, false));
    }

    #[test]
    fn sanitize_toglie_protetti_e_doppioni() {
        let mut c = cfg();
        c.extra_kill = vec!["LSASS".into(), "obs64.exe".into(), "obs64".into(), "  ".into(), "".into()];
        c.extra_keep = vec!["obs64".into()];
        c.chips = vec![
            Chip { name: "obs64".into(), action: "kill".into() },
            Chip { name: "obs64".into(), action: "keep".into() },
            Chip { name: "lsass".into(), action: "kill".into() },
        ];
        let rej = sanitize_config(&mut c);
        assert!(rej.iter().any(|x| x == "lsass"));
        // explorer (HARD_DENY) scartato da extra_kill
        let mut c2 = cfg();
        c2.extra_kill = vec!["explorer".into()];
        let r2 = sanitize_config(&mut c2);
        assert!(c2.extra_kill.is_empty());
        assert!(r2.iter().any(|x| x == "explorer"));
        assert!(c.extra_kill.is_empty());
        assert_eq!(c.extra_keep, vec!["obs64".to_string()]);
        assert_eq!(c.chips.len(), 1);
        assert_eq!(c.chips[0].action, "keep");
    }

    #[test]
    fn write_atomic_lascia_bak_e_sostituisce() {
        let dir = std::env::temp_dir().join(format!("einherjar-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let f = dir.join("prova.json");
        write_atomic(&f, "{\"v\":1}").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "{\"v\":1}");
        write_atomic(&f, "{\"v\":2}").unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "{\"v\":2}");
        assert_eq!(fs::read_to_string(dir.join("prova.json.bak")).unwrap(), "{\"v\":1}");
        assert!(!dir.join("prova.json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_limiti_e_caratteri() {
        let mut c = cfg();
        // nome troppo lungo / caratteri strani / servizio non valido
        c.extra_kill = vec!["a".repeat(200), "obs;calc".into(), "obs64".into()];
        c.extra_keep_svc = vec!["SysMain".into(), "X".into(), "bad name".into(), "sysmain".into()];
        c.extra_bench = vec!["obs64".into(), "hwinfo64".into(), "hwinfo64".into()];
        c.extra_keep = vec!["obs64".into()];
        c.lang = "de".into();
        let _ = sanitize_config(&mut c);
        assert_eq!(c.extra_kill, Vec::<String>::new(), "obs64 e' in keep e vince");
        assert_eq!(c.extra_keep_svc, vec!["sysmain".to_string()]);
        assert_eq!(c.extra_bench, vec!["hwinfo64".to_string()]);
        assert_eq!(c.lang, "it");
        // troppi nomi: taglia a MAX_NAMES
        let mut c2 = cfg();
        c2.extra_kill = (0..500).map(|i| format!("app{}", i)).collect();
        sanitize_config(&mut c2);
        assert_eq!(c2.extra_kill.len(), MAX_NAMES);
        // chip con azione ignota scartata, azioni valide ammesse
        let mut c3 = cfg();
        c3.extra_kill = vec!["obs64".into()];
        c3.extra_keep = vec!["hwinfo64".into()];
        c3.chips = vec![
            Chip { name: "obs64".into(), action: "kill".into() },
            Chip { name: "hwinfo64".into(), action: "keep".into() },
            Chip { name: "obs64".into(), action: "boh".into() },
        ];
        sanitize_config(&mut c3);
        assert_eq!(c3.chips.len(), 2);
        assert!(c3.chips.iter().all(|x| x.action == "kill" || x.action == "keep"));
    }

    #[test]
    fn voci_di_stato_non_valide_scartate() {
        let mut a = AppEntry { name: "x".into(), path: "relative\\x.exe".into(), cmd: String::new() };
        assert!(app_entry_check(&a).is_err());
        a.path = "C:\\Users\\kiwiv\\AppData\\Local\\Temp\\evil.exe".into();
        assert!(app_entry_check(&a).is_err());
        a.path = "C:\\Windows\\System32\\notepad.exe".into();
        assert!(app_entry_check(&a).is_err());
        a.path = "C:\\Program Files\\Sicuro\\programma.pif".into();
        assert!(app_entry_check(&a).is_err());
        a.name = "msedgewebview2".into();
        a.path = "C:\\Program Files (x86)\\Microsoft\\EdgeWebView\\Application\\120\\msedgewebview2.exe".into();
        assert!(rules::NO_RESTART.contains(&"msedgewebview2")); // escluso per lista
        assert!(app_entry_check(&a).is_err());
    }

    #[test]
    fn deny_semantica_utility_vs_critici() {
        // utility di monitoraggio: protette di default, chiudibili se l'utente lo chiede
        let c = cfg();
        assert!(is_denied("hwinfo64", &c, false));
        assert!(is_denied("rtss", &c, false));
        let mut c2 = cfg();
        c2.extra_kill = vec!["rtss".into(), "msiafterburner".into()];
        assert!(!is_denied("rtss", &c2, false), "extra_kill esplicito deve chiudere RTSS");
        // in Bench i strumenti marcati Bench si chiudono anche senza extra_kill
        assert!(!is_denied("hwinfo64", &c, true));
        assert!(!is_denied("rtss", &c2, true));
        // critici: niente da fare
        let mut c3 = cfg();
        c3.extra_kill = vec!["explorer".into(), "msmpeng".into(), "cua-driver".into()];
        for n in ["explorer", "msmpeng", "cua-driver"] {
            assert!(is_denied(n, &c3, false), "{} non deve essere chiudibile", n);
            assert!(is_denied(n, &c3, true), "{} non deve essere chiudibile in bench", n);
        }
        // extra_bench puo' contenere strumenti in DENY_NAMES
        let mut c4 = cfg();
        c4.extra_bench = vec!["hwinfo64".into(), "explorer".into()];
        sanitize_config(&mut c4);
        assert_eq!(c4.extra_bench, vec!["hwinfo64".to_string()]);
    }


    #[test]
    fn redazione_segreti() {
        assert_eq!(redact_cmd("app.exe --password hunter2 --user bob"), "app.exe --password *** --user bob");
        assert_eq!(redact_cmd("app.exe --token=abc123 --x 1"), "app.exe --token=*** --x 1");
        assert_eq!(redact_cmd("curl https://user:pass@example.com/x"), "curl https://***@example.com/x");
        assert_eq!(redact_cmd("app.exe Authorization: Bearer abc.def"), "app.exe Authorization: Bearer ***");
        assert_eq!(redact_cmd("app.exe -c C:\\\\Program Files\\\\ok"), "app.exe -c C:\\\\Program Files\\\\ok");
        assert_eq!(redact_cmd("API_KEY=zzz.exe"), "API_KEY=***");
    }

    #[test]
    fn rotazione_log_per_eta_e_dimensione() {
        let dir = std::env::temp_dir().join(format!("einherjar-logs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("run-old.jsonl");
        let a = dir.join("run-a.jsonl");
        let b = dir.join("run-b.jsonl");
        let keep = dir.join("nota.txt");
        fs::write(&old, vec![b'x'; 100]).unwrap();
        fs::write(&a, vec![b'x'; 100]).unwrap();
        fs::write(&b, vec![b'x'; 100]).unwrap();
        fs::write(&keep, b"txt").unwrap();
        // invecchia old di 40 giorni
        set_file_mtime(&old).unwrap();
        // eta': rimuove solo old
        let _ = prune_logs_in(&dir, 30, 1000);
        assert!(!old.exists());
        assert!(a.exists() && b.exists());
        // dimensione: con cap 150 byte resta un solo .jsonl
        let _ = prune_logs_in(&dir, 30, 150);
        let left: Vec<_> = fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".jsonl")).collect();
        assert_eq!(left.len(), 1);
        assert!(keep.exists(), "i file non .jsonl non si toccano");
        let _ = fs::remove_dir_all(&dir);
    }

fn set_file_mtime(p: &Path) -> std::io::Result<()> {
    // imposta l'ultima modifica a 40 giorni fa (File::set_modified, Rust >= 1.75)
    let when = std::time::SystemTime::now() - std::time::Duration::from_secs(40 * 86400);
    let f = fs::OpenOptions::new().write(true).open(p)?;
    f.set_modified(when)
}


    #[test]
    fn motivi_e_anteprima() {
        let f = Flags::default();
        let mut c = Config::default();
        c.extra_bench = vec!["hwinfo64".into()];
        c.extra_keep = vec!["tailscale-ipn".into()];
        c.extra_kill = vec!["obs64".into()];
        assert_eq!(classify_one("hwinfo64", &f, &c), ("bench".to_string(), "bench-user"));
        assert_eq!(classify_one("aquasuite", &f, &c), ("bench".to_string(), "bench-list"));
        assert_eq!(classify_one("tailscale-ipn", &f, &c), ("keep".to_string(), "keep-user"));
        assert_eq!(classify_one("obs64", &f, &c), ("kill".to_string(), "kill-user"));
        assert_eq!(classify_one("explorer", &f, &c), ("keep".to_string(), "deny-list"));
        assert_eq!(classify_one("msedge", &f, &c), ("cond".to_string(), "cond-flag"));
        assert_eq!(classify_one("msedgewebview2", &f, &c), ("managed".to_string(), "no-restart"));
        assert_eq!(classify_one("qwertyuiop123", &f, &c).1, "new");
        // anteprima: cosa verrebbe chiuso
        assert!(would_kill("obs64", &f, &c, false));
        assert!(!would_kill("hwinfo64", &f, &c, false), "bench non si tocca in gaming");
        assert!(would_kill("hwinfo64", &f, &c, true), "in bench si chiude");
        let mut c2 = c.clone();
        c2.extra_keep.push("hwinfo64".into());
        assert!(!would_kill("hwinfo64", &f, &c2, true), "tieni aperto vince anche su bench");
        assert!(!would_kill("explorer", &f, &c, true));
        // preview reale non deve andare in panico e deve essere coerente
        let p = preview(Mode::Gaming, &f, &c);
        assert_eq!(p.mode, "gaming");
        assert!(p.apps.iter().all(|a| a.kind == "app"));
    }


    #[test]
    fn streaming_guard_e_cronologia_bench() {
        // config: guard acceso di default
        assert!(Config::default().stream_guard);
        // processi/porte dello streaming riconosciuti
        assert!(is_stream_proc("apollo"));
        assert!(is_stream_proc("sunshine"));
        assert!(is_stream_proc("sunshinesvc"));
        assert!(!is_stream_proc("notepad"));
        assert!(STREAM_PORTS.contains(&47989));

        // guard spento nelle impostazioni: mai attivo, qualunque cosa dica netstat
        let mut cg = Config::default();
        cg.stream_guard = false;
        assert!(!guard_active(&cg));

        // trim cronologia: tiene solo le ultime BENCH_HISTORY_MAX
        let mut v: Vec<BenchRun> = (0..40)
            .map(|i| BenchRun { ts: format!("t{}", i), killed: i, ..Default::default() })
            .collect();
        v = trim_bench_history(v);
        assert_eq!(v.len(), BENCH_HISTORY_MAX);
        assert_eq!(v[0].killed, 10);
        assert_eq!(v.last().unwrap().killed, 39);
        // vuoto resta vuoto
        assert!(trim_bench_history(Vec::new()).is_empty());
    }


    #[test]
    fn esito_kill_not_found_non_e_fallimento() {
        // contratto: un processo gia' sparito (NotFound) e' "chiuso", non un fallimento
        use sys::KillOutcome::*;
        assert_eq!(kill_effect(&Killed), KillEffect::Closed);
        assert_eq!(kill_effect(&TargetChanged), KillEffect::Changed);
        assert_eq!(kill_effect(&NotFound), KillEffect::Gone);
        assert_eq!(kill_effect(&AccessDenied), KillEffect::Failed("access-denied"));
        assert_eq!(kill_effect(&Failed), KillEffect::Failed("failed"));
    }


    #[test]
    fn descrizioni_in_chiaro() {
        // programmi noti
        assert!(crate::desc::program("msedge").is_some());
        assert!(crate::desc::program("MSEDGE.EXE").is_some());
        assert!(crate::desc::program("telegram").is_some());
        assert!(crate::desc::program("programma-inventato-xyz").is_none());
        // servizi noti (nome breve e nome visualizzato)
        assert!(crate::desc::service("DiagTrack").is_some());
        assert!(crate::desc::service("SysMain").is_some());
        assert!(crate::desc::service("AQ").is_none());
        assert!(crate::desc::service("Aqua Computer Service").is_some());
        assert!(crate::desc::service("wpnusersvc*").is_some());
        // fallback exe: un eseguibile di sistema ha una descrizione nelle risorse di versione
        let d = sys::file_description("C:\\Windows\\System32\\dwm.exe");
        assert!(d.is_some() && !d.unwrap().is_empty(), "FileDescription di dwm.exe");
        // nome ignoto + exe inesistente: nessuna descrizione, nessun panico
        let (it, en) = program_desc("programma-inventato-xyz", "C:\\inesistente\\evil.exe");
        assert!(it.is_empty() && en.is_empty());
    }

}
