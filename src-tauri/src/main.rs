#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desc;
mod engine;
mod lock;
mod preset;
mod rules;
mod sys;
mod update;

use engine::{ClassRow, Config, Ev, Flags, Mode, Preview, RestoreOutcome, State, Summary};
use serde::Serialize;
use std::fs;
use tauri::Emitter;

#[derive(Serialize)]
struct SysState {
    admin: bool,
    processes: usize,
    ram_total_mb: u64,
    ram_free_mb: u64,
    data_dir: String,
    log_dir: String,
    version: String,
    state_active: bool,
    state_since: String,
    /// true se lo stato attivo e' un ripristino parziale da completare
    state_partial: bool,
    /// true se l'ultima sessione attiva era Bench
    state_bench: bool,
    flags_present: Vec<String>,
}

fn current_state() -> SysState {
    let snap = engine::snapshot();
    let st = engine::stats(snap.len());
    let saved = engine::load_state();
    SysState {
        admin: sys::is_admin(),
        processes: st.count,
        ram_total_mb: st.total_mb,
        ram_free_mb: st.free_mb,
        data_dir: engine::data_dir().to_string_lossy().to_string(),
        log_dir: engine::log_dir().to_string_lossy().to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        state_active: saved.active,
        state_since: saved.since,
        state_partial: saved.active && saved.partial,
        state_bench: saved.bench,
        flags_present: engine::flag_presence(),
    }
}

#[tauri::command]
async fn system_state() -> SysState {
    tauri::async_runtime::spawn_blocking(current_state).await.unwrap_or(SysState {
        admin: false,
        processes: 0,
        ram_total_mb: 0,
        ram_free_mb: 0,
        data_dir: String::new(),
        log_dir: String::new(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        state_active: false,
        state_since: String::new(),
        state_partial: false,
        state_bench: false,
        flags_present: Vec::new(),
    })
}

#[tauri::command]
fn get_config() -> Result<Config, String> {
    // Err solo se config.json esiste ma e' illeggibile (copia in config.json.bak)
    engine::try_load_config()
}

#[tauri::command]
fn set_config(cfg: Config) -> Result<Config, String> {
    let mut c = cfg;
    engine::sanitize_config(&mut c);
    engine::save_config(&c)?;
    Ok(c)
}

#[tauri::command]
async fn classify() -> Vec<ClassRow> {
    tauri::async_runtime::spawn_blocking(|| {
        let cfg = engine::load_config();
        engine::classify(&cfg.flags, &cfg)
    })
    .await
    .unwrap_or_default()
}

// I comandi sono async + spawn_blocking: il thread della GUI resta libero e la
// finestra continua a ridisegnarsi mentre il motore lavora (altrimenti WebView2
// va in finestra bianca fino a fine esecuzione).
#[tauri::command]
async fn run_mode(app: tauri::AppHandle, mode: String, dry_run: bool, exclude: Option<Vec<String>>) -> Result<Summary, String> {
    let cfg = engine::try_load_config()?;
    let m = if mode == "bench" { Mode::Bench } else { Mode::Gaming };
    let excl = exclude.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        let a = app.clone();
        let cb = move |ev: Ev| {
            let _ = a.emit("progress", ev);
        };
        engine::run(m, &cfg.flags, &cfg, dry_run, &excl, &cb)
    })
    .await
    .map_err(|e| format!("thread: {}", e))?
}

/// Anteprima di cio' che verrebbe chiuso adesso (per la finestra di conferma).
#[tauri::command]
async fn plan_preview(mode: String) -> Result<Preview, String> {
    let cfg = engine::try_load_config()?;
    let m = if mode == "bench" { Mode::Bench } else { Mode::Gaming };
    tauri::async_runtime::spawn_blocking(move || engine::preview(m, &cfg.flags, &cfg))
        .await
        .map_err(|e| format!("thread: {}", e))
}

#[tauri::command]
async fn restore_now(app: tauri::AppHandle, dry_run: bool) -> Result<RestoreOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let a = app.clone();
        let cb = move |ev: Ev| {
            let _ = a.emit("progress", ev);
        };
        engine::restore(dry_run, &cb)
    })
    .await
    .map_err(|e| format!("thread: {}", e))?
}

#[tauri::command]
fn relaunch_admin() -> bool {
    sys::relaunch_admin()
}

#[tauri::command]
async fn service_table() -> Vec<engine::SvcRow> {
    tauri::async_runtime::spawn_blocking(|| {
        let cfg = engine::load_config();
        engine::service_rows(&cfg)
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
async fn service_plan(bench: bool) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = engine::load_config();
        engine::service_plan(bench, &cfg.flags, &cfg)
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
fn state_info() -> State {
    engine::load_state()
}

/// Cronologia delle corse Bench (per il confronto before/after).
#[tauri::command]
fn bench_history() -> Vec<engine::BenchRun> {
    engine::load_bench_history()
}

// ---------------------------------------------------------------------------
// Aggiornamenti
// ---------------------------------------------------------------------------
#[tauri::command]
async fn check_update() -> update::UpdateInfo {
    tauri::async_runtime::spawn_blocking(update::check).await.unwrap_or_default()
}

#[tauri::command]
async fn apply_update() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let info = update::check();
        if info.error != "" && !info.has_update {
            return Err(format!("controllo aggiornamenti: {}", info.error));
        }
        update::apply(&info)
    })
    .await
    .unwrap_or_else(|e| Err(format!("thread: {}", e)))
}

#[tauri::command]
fn exit_now() -> bool {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::process::exit(0);
    });
    true
}

/// Validazione stretta degli URL che l'app puo' aprire: solo github.com, repo kiwivda/einherjar.
pub fn is_allowed_url(url: &str) -> bool {
    if url.len() > 300 || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let rest = match url.strip_prefix("https://") {
        Some(r) => r,
        None => return false,
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    // niente credenziali, porte o host artefatti
    if authority != "github.com" {
        return false;
    }
    if path.contains("..") || path.contains('@') || path.contains('\\') || path.contains('?') {
        return false;
    }
    // frammento ammesso solo con caratteri sicuri (#readme, #install)
    let base = match path.split_once('#') {
        Some((b, frag)) => {
            if frag.is_empty() || !frag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return false;
            }
            b
        }
        None => path,
    };
    base == "/kiwivda/einherjar" || base.starts_with("/kiwivda/einherjar/") || base == "/kiwivda/einherjar.git"
}

#[tauri::command]
fn open_url(url: String) -> bool {
    if !is_allowed_url(&url) {
        return false;
    }
    sys::open_url_shell(&url)
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------
fn con_print(s: &str) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Storage::FileSystem::WriteFile;
        use windows_sys::Win32::System::Console::{
            AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_OUTPUT_HANDLE,
        };
        AttachConsole(ATTACH_PARENT_PROCESS);
        for h in [STD_OUTPUT_HANDLE] {
            let handle = GetStdHandle(h);
            if handle.is_null() || handle == (-1isize) as _ {
                continue;
            }
            let bytes = s.as_bytes();
            let mut written = 0u32;
            let _ = WriteFile(handle, bytes.as_ptr(), bytes.len() as u32, &mut written, std::ptr::null_mut());
        }
    }
    #[cfg(not(windows))]
    print!("{}", s);
}

const CLI_RUN_ARGS: &[&str] = &[
    "--dry-run",
    "--json",
    "--keep-hermes",
    "--no-keep-overlay",
    "--kill-overlay",
    "--keep-edge",
    "--kill-steam",
    "--keep-streaming",
    "--keep-docker",
    "--kill-docker",
    "--keep-wsl",
    "--kill-wsl",
];

/// Flag effettivi: parte da quelli salvati nella configurazione e applica gli override da riga.
fn cli_flags(base: &Flags, args: &[String]) -> Flags {
    let mut f = base.clone();
    if args.iter().any(|a| a == "--keep-hermes") {
        f.keep_hermes = true;
    }
    if args.iter().any(|a| a == "--no-keep-overlay" || a == "--kill-overlay") {
        f.keep_overlay = false;
    }
    if args.iter().any(|a| a == "--keep-edge") {
        f.keep_edge = true;
    }
    if args.iter().any(|a| a == "--kill-steam") {
        f.kill_steam = true;
    }
    if args.iter().any(|a| a == "--keep-streaming") {
        f.keep_streaming = true;
    }
    if args.iter().any(|a| a == "--keep-docker") {
        f.kill_docker = false;
    }
    if args.iter().any(|a| a == "--kill-docker") {
        f.kill_docker = true;
    }
    if args.iter().any(|a| a == "--keep-wsl") {
        f.kill_wsl = false;
    }
    if args.iter().any(|a| a == "--kill-wsl") {
        f.kill_wsl = true;
    }
    f
}

fn cli_run(mode: Mode, args: &[String]) -> i32 {
    // argomenti sconosciuti = errore, mai eseguire per un refuso (es. --dryrun)
    let mut exclude: Vec<String> = Vec::new();
    let mut i = 1;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--exclude" {
            let v = match args.get(i + 1) {
                Some(v) => v,
                None => {
                    con_print("--exclude vuole un elenco di nomi separati da virgola\n");
                    return 2;
                }
            };
            for n in v.split(',') {
                let n = n.trim().to_lowercase();
                if !n.is_empty() {
                    exclude.push(n);
                }
            }
            i += 2;
            continue;
        }
        if !CLI_RUN_ARGS.contains(&a) {
            con_print(&format!("argomento sconosciuto: {} (usa --dry-run per simulare)\n", a));
            return 2;
        }
        i += 1;
    }
    let dry = args.iter().any(|a| a == "--dry-run");
    let json = args.iter().any(|a| a == "--json");
    let cfg = engine::load_config();
    let flags = cli_flags(&cfg.flags, args);
    let cb = |ev: Ev| {
        if json {
            return;
        }
        if let Some(line) = ev.line {
            con_print(&format!("{}\n", line));
        } else {
            con_print(&format!("[{:>3}%] {} ({}) {}\n", ev.pct, ev.phase, ev.elapsed, ev.current));
        }
    };
    let s = match engine::run(mode, &flags, &cfg, dry, &exclude, &cb) {
        Ok(s) => s,
        Err(e) => {
            con_print(&format!("errore: {}\n", e));
            return if e.contains("in corso") || e.contains("lock") { 3 } else { 1 };
        }
    };
    if json {
        con_print(&(serde_json::to_string_pretty(&s).unwrap_or_default() + "\n"));
    } else {
        let vram = if s.vram_total_mb > 0 {
            format!("VRAM libera: {} -> {} MB (su {})\n", s.vram_free_before_mb, s.vram_free_after_mb, s.vram_total_mb)
        } else {
            String::new()
        };
        con_print(&format!(
            "\n== {} {} ==\nProcessi: {} -> {}\nRAM libera: {} -> {} MB\n{}Chiusi: {} processi (~{} MB), servizi fermati: {} (falliti {})\nFalliti: {} · già chiusi: {} · cambiati: {} · esclusi: {}{}\nTempo: {}s\nLog: {}\n",
            if dry { "DRY-RUN" } else { "ESEGUITO" },
            if mode == Mode::Bench { "bench" } else { "gaming" },
            s.before_count, s.after_count, s.before_free_mb, s.after_free_mb, vram, s.killed, s.freed_mb, s.services, s.svc_failed,
            s.failed, s.gone, s.changed, s.excluded, if s.stream_guard { " · Streaming Guard attivo" } else { "" }, s.elapsed_s, s.log_path
        ));
    }
    0
}

fn cli_restore(args: &[String]) -> i32 {
    let dry = args.iter().any(|a| a == "--dry-run");
    let json = args.iter().any(|a| a == "--json");
    let cb = |ev: Ev| {
        if json {
            return;
        }
        if let Some(line) = ev.line {
            con_print(&format!("{}\n", line));
        }
    };
    let o = match engine::restore(dry, &cb) {
        Ok(o) => o,
        Err(e) => {
            con_print(&format!("errore: {}\n", e));
            return if e.contains("in corso") || e.contains("lock") { 3 } else { 1 };
        }
    };
    if json {
        con_print(&(serde_json::to_string_pretty(&o).unwrap_or_default() + "\n"));
    } else {
        con_print(&format!(
            "Ripristino {} - fonte: {}\nServizi ok: {}\nServizi warn: {}\nApp riaperte: {}\nSaltate: {}\nHermes: {}\nDocker: {}\nTempo: {}s\n",
            if dry { "DRY-RUN" } else if o.partial { "PARZIALE" } else { "fatto" },
            o.source,
            o.services_ok.len(),
            o.services_warn.iter().map(|n| format!("{} ({})", n.name, n.code)).collect::<Vec<_>>().join(", "),
            o.apps.join(", "),
            o.skipped.iter().map(|n| format!("{} ({})", n.name, n.code)).collect::<Vec<_>>().join(", "),
            o.hermes.join(", "),
            o.docker,
            o.elapsed_s
        ));
        if o.partial {
            con_print(&format!("Da riprovare: {}\n", o.remaining.join(", ")));
        }
    }
    if dry {
        0
    } else if o.partial {
        5
    } else {
        0
    }
}

/// einherjar.exe verify <file> [-x firma.minisig] — controlla la firma minisign di un file.
fn cli_verify(args: &[String]) -> i32 {
    let file = match args.get(1) {
        Some(f) if !f.starts_with('-') => f.clone(),
        _ => {
            con_print("uso: einherjar.exe verify <file> [-x firma.minisig]\n");
            return 2;
        }
    };
    let sig_path = match args.windows(2).find(|w| w[0] == "-x").map(|w| w[1].clone()) {
        Some(s) => s,
        None => format!("{}.minisig", file),
    };
    let data = match fs::read(&file) {
        Ok(d) => d,
        Err(e) => {
            con_print(&format!("lettura {}: {}\n", file, e));
            return 1;
        }
    };
    let sig = match fs::read_to_string(&sig_path) {
        Ok(s) => s,
        Err(e) => {
            con_print(&format!("lettura firma {}: {}\n", sig_path, e));
            return 1;
        }
    };
    match update::verify_signature(&data, &sig) {
        Ok(()) => {
            con_print(&format!("firma valida: {}\n", file));
            0
        }
        Err(e) => {
            con_print(&format!("firma NON valida: {}\n", e));
            1
        }
    }
}

fn cli_audit(args: &[String]) -> i32 {
    let cfg = engine::load_config();
    let rows = engine::classify(&cfg.flags, &cfg);
    if args.iter().any(|a| a == "--json") {
        con_print(&(serde_json::to_string_pretty(&rows).unwrap_or_default() + "\n"));
        return 0;
    }
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for r in &rows {
        *counts.entry(r.class.as_str()).or_default() += 1;
    }
    let mut out = String::new();
    out.push_str(&format!("AUDIT - {} nomi distinti\n", rows.len()));
    for (k, v) in &counts {
        out.push_str(&format!("  {:<8} {}\n", k, v));
    }
    out.push_str("\nNUOVI / non classificati:\n");
    for r in rows.iter().filter(|r| r.class == "new").take(40) {
        out.push_str(&format!("  {:>6} MB  {:>2}x  {:<30} {}\n", r.mb, r.count, r.name, r.path));
    }
    con_print(&out);
    0
}

const HELP: &str = "Einherjar — Gaming/Bench Mode
Uso: einherjar.exe <comando> [opzioni]

Comandi:
  gaming  [--dry-run] [--json] [--exclude nome,nome] [--keep-hermes] [--no-keep-overlay] [--keep-edge]
          [--kill-steam] [--keep-streaming] [--keep-docker|--kill-docker] [--keep-wsl|--kill-wsl]
  bench   [stesse opzioni di gaming]
  restore [--dry-run] [--json]
  audit | classify [--json]
  plan [gaming|bench]            anteprima JSON di cosa verrebbe chiuso
  history                        cronologia corse Bench (confronto before/after)
  status
  svc table | svc <nome> [state|start|stop]
  ps [--json] [--session N] [--name PAT] [--sort name|pid|mem|session]
  verify <file> [-x firma.minisig]
  check-update | upd-download | upd-apply
  --selftest [--print] | --version | --help

Codici di uscita: 0 ok · 1 errore · 2 uso/argomenti · 3 operazione gia' in corso (lock) · 5 ripristino parziale
";

/// einherjar.exe ps [--json] [--session N] [--name PAT] [--sort name|pid|mem|session]
fn cli_ps(args: &[String]) -> i32 {
    let mut json = false;
    let mut session: Option<u32> = None;
    let mut name_pat = String::new();
    let mut sort = "mem".to_string();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--session" => {
                i += 1;
                match args.get(i).and_then(|x| x.parse::<u32>().ok()) {
                    Some(n) => session = Some(n),
                    None => {
                        con_print("ps: --session vuole un numero\n");
                        return 2;
                    }
                }
            }
            "--name" => {
                i += 1;
                match args.get(i) {
                    Some(x) => name_pat = x.to_lowercase(),
                    None => {
                        con_print("ps: --name vuole un testo\n");
                        return 2;
                    }
                }
            }
            "--sort" => {
                i += 1;
                match args.get(i).map(|x| x.as_str()) {
                    Some("name") => sort = "name".into(),
                    Some("pid") => sort = "pid".into(),
                    Some("mem") => sort = "mem".into(),
                    Some("session") => sort = "session".into(),
                    _ => {
                        con_print("ps: --sort accetta name|pid|mem|session\n");
                        return 2;
                    }
                }
            }
            other if other.starts_with('-') => {
                con_print(&format!("ps: opzione sconosciuta {}\n", other));
                return 2;
            }
            other => {
                // compatibilita': primo argomento posizionale = filtro per nome
                if name_pat.is_empty() {
                    name_pat = other.to_lowercase();
                } else {
                    con_print(&format!("ps: argomento di troppo {}\n", other));
                    return 2;
                }
            }
        }
        i += 1;
    }
    let mut snap: Vec<engine::ProcInfo> = engine::snapshot()
        .into_iter()
        .filter(|p| session.map(|s| p.session == s).unwrap_or(true))
        .filter(|p| name_pat.is_empty() || p.name.contains(&name_pat) || p.exe.to_lowercase().contains(&name_pat))
        .collect();
    match sort.as_str() {
        "name" => snap.sort_by(|a, b| a.name.cmp(&b.name).then(a.pid.cmp(&b.pid))),
        "pid" => snap.sort_by_key(|p| p.pid),
        "session" => snap.sort_by(|a, b| a.session.cmp(&b.session).then(a.name.cmp(&b.name))),
        _ => snap.sort_by(|a, b| b.mem_mb.partial_cmp(&a.mem_mb).unwrap_or(std::cmp::Ordering::Equal)),
    }
    if json {
        let rows: Vec<serde_json::Value> = snap
            .iter()
            .map(|p| {
                serde_json::json!({
                    "pid": p.pid, "ppid": p.ppid, "name": p.name, "session": p.session,
                    "mb": (p.mem_mb * 10.0).round() / 10.0, "created": p.created, "exe": p.exe
                })
            })
            .collect();
        con_print(&(serde_json::to_string_pretty(&rows).unwrap_or_default() + "\n"));
    } else {
        for p in &snap {
            con_print(&format!(
                "{:>7} {:>7} s{:<3} {:>8.1}MB  {:<28} {}\n",
                p.pid, p.ppid, p.session, p.mem_mb, p.name, p.exe
            ));
        }
        con_print(&format!("totale={}\n", snap.len()));
    }
    0
}

fn write_selftest() -> SysState {
    let st = current_state();
    let _ = fs::create_dir_all(engine::log_dir());
    let out = engine::log_dir().join("selftest.json");
    let _ = fs::write(&out, serde_json::to_string_pretty(&st).unwrap_or_default());
    st
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().cloned().unwrap_or_default();

    match cmd.as_str() {
        "--selftest" => {
            let st = write_selftest();
            if args.iter().any(|a| a == "--print") {
                con_print(&(serde_json::to_string_pretty(&st).unwrap_or_default() + "\n"));
            }
            return;
        }
        "--version" | "version" => {
            con_print(&format!("Einherjar {}\n", env!("CARGO_PKG_VERSION")));
            return;
        }
        "--help" | "-h" | "help" => {
            con_print(HELP);
            return;
        }
        "gaming" => {
            std::process::exit(cli_run(Mode::Gaming, &args));
        }
        "bench" => {
            std::process::exit(cli_run(Mode::Bench, &args));
        }
        "restore" => {
            std::process::exit(cli_restore(&args));
        }
        "audit" | "classify" => {
            std::process::exit(cli_audit(&args));
        }
        "ps" => {
            std::process::exit(cli_ps(&args));
        }
        "status" => {
            let st = current_state();
            con_print(&(serde_json::to_string_pretty(&st).unwrap_or_default() + "\n"));
            std::process::exit(0);
        }
        "svc" => {
            // debug: einherjar.exe svc <nome> [state|start|stop]  |  einherjar.exe svc table
            let name = args.get(1).cloned().unwrap_or_default();
            if name == "table" {
                let cfg = engine::load_config();
                let res = engine::service_rows(&cfg);
                con_print(&(serde_json::to_string(&res).unwrap_or_default() + "\n"));
                std::process::exit(0);
            }
            let action = args.get(2).cloned().unwrap_or_else(|| "state".into());
            let out = match action.as_str() {
                "stop" => {
                    let o = sys::service_stop_ex(&name, 4000);
                    format!("stop {} -> {} ({})\n", name, o.is_ok(), o.code())
                }
                "start" => format!("start {} -> {}\n", name, sys::service_start(&name)),
                "state" | "" => format!("{} state={} start_type={}\n", name, sys::service_state(&name), sys::service_start_type(&name)),
                other => format!("azione sconosciuta: {} (usa state|start|stop)\n", other),
            };
            con_print(&out);
            std::process::exit(0);
        }
        "verify" => {
            std::process::exit(cli_verify(&args));
        }
        "history" => {
            let h = engine::load_bench_history();
            con_print(&(serde_json::to_string_pretty(&h).unwrap_or_default() + "\n"));
            std::process::exit(0);
        }
        "plan" => {
            // einherjar.exe plan [gaming|bench] [--json] — anteprima senza eseguire nulla
            let cfg = engine::load_config();
            let mode = if args.get(1).map(|x| x.as_str()) == Some("bench") { Mode::Bench } else { Mode::Gaming };
            let p = engine::preview(mode, &cfg.flags, &cfg);
            con_print(&(serde_json::to_string_pretty(&p).unwrap_or_default() + "\n"));
            std::process::exit(0);
        }
        "check-update" => {
            let info = update::check();
            con_print(&(serde_json::to_string_pretty(&info).unwrap_or_default() + "\n"));
            std::process::exit(if info.has_update { 0 } else { 0 });
        }
        "upd-download" => {
            let info = update::check();
            match update::download(&info) {
                Ok(p) => con_print(&format!("scaricato: {}\n", p.to_string_lossy())),
                Err(e) => con_print(&format!("errore: {}\n", e)),
            }
            std::process::exit(0);
        }
        "upd-apply" => {
            let info = update::check();
            match update::apply(&info) {
                Ok(p) => con_print(&format!("aggiornamento pronto: {}\n", p)),
                Err(e) => con_print(&format!("errore: {}\n", e)),
            }
            std::process::exit(0);
        }
        _ => {}
    }

    let _ = fs::create_dir_all(engine::data_dir());
    let _ = fs::create_dir_all(engine::log_dir());

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            system_state,
            get_config,
            set_config,
            classify,
            run_mode,
            plan_preview,
            restore_now,
            relaunch_admin,
            service_plan,
            service_table,
            state_info,
            bench_history,
            check_update,
            apply_update,
            exit_now,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("errore avvio Einherjar");
}

#[cfg(test)]
mod tests {
    use super::is_allowed_url;

    #[test]
    fn url_ammessi() {
        assert!(is_allowed_url("https://github.com/kiwivda/einherjar"));
        assert!(is_allowed_url("https://github.com/kiwivda/einherjar/releases/tag/v0.10.0"));
        assert!(is_allowed_url("https://github.com/kiwivda/einherjar#readme"));
    }

    #[test]
    fn url_rifiutati() {
        assert!(!is_allowed_url("http://github.com/kiwivda/einherjar"));
        assert!(!is_allowed_url("https://github.com/kiwivda/einherjar.attacker.example"));
        assert!(!is_allowed_url("https://github.com@evil.example/kiwivda/einherjar"));
        assert!(!is_allowed_url("https://github.com:443/kiwivda/einherjar"));
        assert!(!is_allowed_url("https://evil.example/kiwivda/einherjar"));
        assert!(!is_allowed_url("https://github.com/kiwivda/einherjar?x=1&calc"));
        assert!(!is_allowed_url("https://github.com/kiwivda/einherjar\r\ncalc"));
        assert!(!is_allowed_url("javascript:alert(1)"));
        assert!(!is_allowed_url("https://github.com/kiwivda/einherjar/../../evil"));
    }
}
