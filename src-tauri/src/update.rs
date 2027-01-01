// Controllo aggiornamenti + self-update via GitHub Releases.
// Nessuna dipendenza HTTP in Rust: usa curl.exe (presente in Windows 10/11) e
// powershell.exe solo per sostituire l'exe a processo chiuso.
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const REPO: &str = "kiwivda/einherjar";
const API: &str = "https://api.github.com/repos/kiwivda/einherjar/releases/latest";

#[derive(Serialize, Clone, Default)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub has_update: bool,
    pub url: String,
    pub page: String,
    pub notes: String,
    pub published: String,
    pub error: String,
}

pub fn current_version() -> String {
    // override di test solo nelle build di debug
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("EINHERJAR_TEST_CURRENT") {
        if !v.trim().is_empty() {
            return v.trim().to_string();
        }
    }
    env!("CARGO_PKG_VERSION").to_string()
}

fn hide(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
}

fn curl(args: &[String]) -> Result<Vec<u8>, String> {
    let mut c = Command::new(crate::sys::sys_file("curl.exe"));
    c.args(["-fsSL", "--max-time", "25", "-A", "Einherjar-Update/1.0"]);
    c.args(args);
    hide(&mut c);
    let out = c.output().map_err(|e| format!("curl: {}", e))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if msg.is_empty() { format!("curl exit {}", out.status) } else { msg.chars().take(180).collect() });
    }
    Ok(out.stdout)
}

fn ver_num(s: &str) -> (u32, u32, u32) {
    let t = s.trim().trim_start_matches(['v', 'V']);
    let core = t.split(['-', '+']).next().unwrap_or("");
    let mut it = core.split('.').map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    ver_num(latest) > ver_num(current)
}

pub fn updates_dir() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("Einherjar")
        .join("updates")
}

pub fn check() -> UpdateInfo {
    let cur = current_version();
    let mut info = UpdateInfo { current: cur.clone(), latest: cur.clone(), ..Default::default() };
    let body = match curl(&[
        API.to_string(),
        "-H".into(),
        "Accept: application/vnd.github+json".into(),
    ]) {
        Ok(b) => b,
        Err(e) => {
            info.error = e;
            return info;
        }
    };
    let v: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            info.error = format!("risposta non valida: {}", e);
            return info;
        }
    };
    let tag = v.get("tag_name").and_then(|x| x.as_str()).unwrap_or("").trim_start_matches(['v', 'V']).to_string();
    if tag.is_empty() {
        info.error = "nessuna release pubblicata".into();
        return info;
    }
    info.latest = tag.clone();
    info.page = v.get("html_url").and_then(|x| x.as_str()).unwrap_or("").to_string();
    info.published = v.get("published_at").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let notes = v.get("body").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    info.notes = notes.chars().take(900).collect();
    if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
        for a in assets {
            if a.get("name").and_then(|n| n.as_str()).map(|n| n.eq_ignore_ascii_case("einherjar.exe")).unwrap_or(false) {
                if let Some(u) = a.get("browser_download_url").and_then(|u| u.as_str()) {
                    info.url = u.to_string();
                }
            }
        }
    }
    if info.url.is_empty() {
        info.url = format!("https://github.com/{}/releases/latest/download/einherjar.exe", REPO);
    }
    if info.page.is_empty() {
        info.page = format!("https://github.com/{}/releases", REPO);
    }
    info.has_update = is_newer(&tag, &cur);
    info
}

pub fn download(info: &UpdateInfo) -> Result<PathBuf, String> {
    if info.latest.is_empty() {
        return Err("versione non nota: controlla prima gli aggiornamenti".into());
    }
    if !info.url.starts_with("https://github.com/") && !info.url.starts_with("https://objects.githubusercontent.com/") && !info.url.starts_with("https://release-assets.githubusercontent.com/") {
        return Err("URL di download non previsto".into());
    }
    let dir = updates_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cartella aggiornamenti: {}", e))?;
    let dest = dir.join(format!("einherjar-{}.exe", info.latest));
    // un file gia' presente in cache non si riusa: si riscarica e si verifica sempre
    let _ = fs::remove_file(&dest);
    let part = dir.join(format!("einherjar-{}.part", info.latest));
    let _ = fs::remove_file(&part);
    curl(&["-o".into(), part.to_string_lossy().to_string(), "--max-time".into(), "300".into(), info.url.clone()])
        .map_err(|e| format!("download: {}", e))?;
    let data = fs::read(&part).map_err(|e| format!("lettura file scaricato: {}", e))?;
    if data.len() < 400_000 || &data[0..2] != b"MZ" {
        let _ = fs::remove_file(&part);
        return Err("il file scaricato non e' un eseguibile valido".into());
    }
    fs::rename(&part, &dest).map_err(|e| format!("salvataggio: {}", e))?;
    Ok(dest)
}

fn ps_quote(p: &str) -> String {
    p.replace('\'', "''")
}

// Scarica il nuovo exe e lancia uno script PowerShell nascosto che, appena il
// processo corrente esce, sostituisce l'exe e riavvia il programma.
pub fn apply(info: &UpdateInfo) -> Result<String, String> {
    if !info.has_update {
        return Err("nessun aggiornamento disponibile".into());
    }
    let exe_new = download(info)?;
    let exe_cur = std::env::current_exe().map_err(|e| format!("percorso exe: {}", e))?;
    // verifica di poter scrivere accanto all'exe
    let probe = exe_cur.with_file_name("einherjar.write-test");
    if let Err(e) = fs::write(&probe, b"x") {
        return Err(format!("cartella dell'exe non scrivibile ({}): aggiorna a mano dalla release", e));
    }
    let _ = fs::remove_file(&probe);

    let dir = updates_dir();
    let log = dir.join("apply.log");
    let script = dir.join("apply-update.ps1");
    let ps = format!(
        "$ErrorActionPreference = 'Stop'\r\n\
$target = '{target}'\r\n\
$new = '{new}'\r\n\
$procId = {pid}\r\n\
$log = '{log}'\r\n\
function Write-Log($m) {{ ('{{0}} {{1}}' -f (Get-Date -Format o), $m) | Out-File -Append -Encoding utf8 $log }}\r\n\
try {{\r\n\
  $deadline = (Get-Date).AddSeconds(30)\r\n\
  while ((Get-Date) -lt $deadline) {{ if (-not (Get-Process -Id $procId -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 400 }}\r\n\
  Start-Sleep -Milliseconds 500\r\n\
  Copy-Item -LiteralPath $target -Destination ($target + '.old') -Force -ErrorAction SilentlyContinue\r\n\
  for ($i = 0; $i -lt 30; $i++) {{ try {{ Copy-Item -LiteralPath $new -Destination $target -Force -ErrorAction Stop; break }} catch {{ Start-Sleep -Milliseconds 500 }} }}\r\n\
  Write-Log ('copiato ' + $new + ' -> ' + $target)\r\n\
  Start-Process -FilePath $target -WorkingDirectory (Split-Path -Parent $target)\r\n\
  Write-Log 'riavviato'\r\n\
  Remove-Item -LiteralPath $new -Force -ErrorAction SilentlyContinue\r\n\
}} catch {{ Write-Log ('errore: ' + $_.Exception.Message) }}\r\n\
Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue\r\n",
        target = ps_quote(&exe_cur.to_string_lossy()),
        new = ps_quote(&exe_new.to_string_lossy()),
        pid = std::process::id(),
        log = ps_quote(&log.to_string_lossy()),
    );
    fs::write(&script, format!("\u{feff}{}", ps)).map_err(|e| format!("script aggiornamento: {}", e))?;
    let mut c = Command::new(crate::sys::powershell_exe());
    c.args([
        "-NoProfile",
        "-WindowStyle",
        "Hidden",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        &script.to_string_lossy(),
    ]);
    hide(&mut c);
    c.spawn().map_err(|e| format!("avvio script aggiornamento: {}", e))?;
    Ok(exe_new.to_string_lossy().to_string())
}
