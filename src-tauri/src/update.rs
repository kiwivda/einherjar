// Controllo aggiornamenti + self-update via GitHub Releases.
// Nessuna dipendenza HTTP in Rust: usa curl.exe (presente in Windows 10/11) e
// powershell.exe solo per sostituire l'exe a processo chiuso.
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const REPO: &str = "kiwivda/einherjar";
/// Chiave pubblica minisign (Ed25519) con cui sono firmate le release. La chiave privata
/// resta fuori dal repository (C:\\Users\\kiwiv\\.minisign\\einherjar.key).
pub const MINISIGN_PUBKEY: &str = "RWQmB1as6GGd9V7OyyFN0qR1P9GSKMLMel6mNSkiM25nF0Ux9jmE/2Jp";
const API: &str = "https://api.github.com/repos/kiwivda/einherjar/releases/latest";

#[derive(Serialize, Clone, Default)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub has_update: bool,
    pub url: String,
    /// URL del file .minisig (obbligatorio: senza firma valida l'aggiornamento si rifiuta)
    pub sig_url: String,
    pub page: String,
    pub notes: String,
    pub published: String,
    pub error: String,
}

/// Verifica la firma minisign (Ed25519, prehash) di un file binario con la chiave pubblica
/// incorporata nell'eseguibile. Accetta solo il formato moderno, non le firme legacy.
pub fn verify_signature(data: &[u8], sig_text: &str) -> Result<(), String> {
    let pk = minisign_verify::PublicKey::from_base64(MINISIGN_PUBKEY).map_err(|e| format!("chiave pubblica: {:?}", e))?;
    let sig = minisign_verify::Signature::decode(sig_text).map_err(|e| format!("firma non valida: {:?}", e))?;
    pk.verify(data, &sig, false).map_err(|e| format!("firma non valida: {:?}", e))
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
            let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if name.eq_ignore_ascii_case("einherjar.exe") {
                if let Some(u) = a.get("browser_download_url").and_then(|u| u.as_str()) {
                    info.url = u.to_string();
                }
            }
            if name.eq_ignore_ascii_case("einherjar.exe.minisig") {
                if let Some(u) = a.get("browser_download_url").and_then(|u| u.as_str()) {
                    info.sig_url = u.to_string();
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
    if info.sig_url.is_empty() {
        return Err("release senza firma minisign: aggiornamento rifiutato".into());
    }
    if !info.sig_url.starts_with("https://github.com/")
        && !info.sig_url.starts_with("https://objects.githubusercontent.com/")
        && !info.sig_url.starts_with("https://release-assets.githubusercontent.com/")
    {
        return Err("URL della firma non previsto".into());
    }
    curl(&["-o".into(), part.to_string_lossy().to_string(), "--max-time".into(), "300".into(), info.url.clone()])
        .map_err(|e| format!("download: {}", e))?;
    let part_sig = dir.join(format!("einherjar-{}.sig.part", info.latest));
    let _ = fs::remove_file(&part_sig);
    curl(&["-o".into(), part_sig.to_string_lossy().to_string(), "--max-time".into(), "60".into(), info.sig_url.clone()])
        .map_err(|e| format!("download firma: {}", e))?;
    let data = fs::read(&part).map_err(|e| format!("lettura file scaricato: {}", e))?;
    if data.len() < 400_000 || &data[0..2] != b"MZ" {
        let _ = fs::remove_file(&part);
        let _ = fs::remove_file(&part_sig);
        return Err("il file scaricato non e' un eseguibile valido".into());
    }
    let sig_text = fs::read_to_string(&part_sig).map_err(|e| format!("lettura firma: {}", e))?;
    if let Err(e) = verify_signature(&data, &sig_text) {
        let _ = fs::remove_file(&part);
        let _ = fs::remove_file(&part_sig);
        return Err(format!("firma minisign non valida: {}", e));
    }
    fs::rename(&part, &dest).map_err(|e| format!("salvataggio: {}", e))?;
    let dest_sig = dir.join(format!("einherjar-{}.exe.minisig", info.latest));
    fs::write(&dest_sig, &sig_text).map_err(|e| format!("salvataggio firma: {}", e))?;
    let _ = fs::remove_file(&part_sig);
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
    // ri-verifica del file su disco: quello che verra' installato e' firmato, punto
    let fresh = fs::read(&exe_new).map_err(|e| format!("rilettura aggiornamento: {}", e))?;
    let sig_path = exe_new.with_file_name(format!("einherjar-{}.exe.minisig", info.latest));
    let sig_text = fs::read_to_string(&sig_path).map_err(|e| format!("firma aggiornamento: {}", e))?;
    verify_signature(&fresh, &sig_text).map_err(|e| format!("firma minisign non valida prima dell'installazione: {}", e))?;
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
function Start-Einherjar {{ Start-Process -FilePath $target -WorkingDirectory (Split-Path -Parent $target) -PassThru }}\r\n\
try {{\r\n\
  $deadline = (Get-Date).AddSeconds(30)\r\n\
  while ((Get-Date) -lt $deadline) {{ if (-not (Get-Process -Id $procId -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 400 }}\r\n\
  Start-Sleep -Milliseconds 500\r\n\
  Copy-Item -LiteralPath $target -Destination ($target + '.old') -Force -ErrorAction SilentlyContinue\r\n\
  $copied = $false\r\n\
  for ($i = 0; $i -lt 30; $i++) {{ try {{ Copy-Item -LiteralPath $new -Destination $target -Force -ErrorAction Stop; $copied = $true; break }} catch {{ Start-Sleep -Milliseconds 500 }} }}\r\n\
  if (-not $copied) {{ throw 'copia del nuovo exe non riuscita' }}\r\n\
  Write-Log ('copiato ' + $new + ' -> ' + $target)\r\n\
  $p = Start-Einherjar\r\n\
  Start-Sleep -Seconds 8\r\n\
  if ($p.HasExited) {{\r\n\
    Write-Log ('il nuovo exe e uscito subito (codice ' + $p.ExitCode + '): ripristino .old')\r\n\
    if (Test-Path -LiteralPath ($target + '.old')) {{ Copy-Item -LiteralPath ($target + '.old') -Destination $target -Force }}\r\n\
    Start-Einherjar | Out-Null\r\n\
    Write-Log 'rollback eseguito'\r\n\
  }} else {{\r\n\
    Write-Log 'riavviato'\r\n\
  }}\r\n\
  Remove-Item -LiteralPath $new -Force -ErrorAction SilentlyContinue\r\n\
}} catch {{ Write-Log ('errore: ' + $_.Exception.Message); if (Test-Path -LiteralPath ($target + '.old')) {{ Copy-Item -LiteralPath ($target + '.old') -Destination $target -Force -ErrorAction SilentlyContinue; Start-Einherjar | Out-Null }} }}\r\n\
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

#[cfg(test)]
mod tests {
    use super::*;

    // vettore firmato con la chiave di produzione (payload fisso, nessun segreto)
    const VECTOR: &[u8] = b"hello-einherjar\n";
    const VECTOR_SIG: &str = "untrusted comment: signature from minisign secret key\n\
RUQmB1as6GGd9Rb6UVfaaV5eAkM7QEgLmNyvHqVFrSh5SV/XTYOfCsEOGKW6mxuG4YOXi+u3Ul2hbpBOuEh1Ho0XIrWfPgWpmgk=\n\
trusted comment: test\n\
6rEJLhRpCZLqoVHnVzucepmjgBbXnD8sYRrQv+w4z+w6vZEhAu5W9YFaLSslw2AyCSNZlyVXRewn+PLeikqpCA==";

    #[test]
    fn firma_valida() {
        verify_signature(VECTOR, VECTOR_SIG).expect("firma di test deve essere valida");
    }

    #[test]
    fn firma_rifiutata_se_manomesso() {
        let mut bad = VECTOR.to_vec();
        bad[0] ^= 1;
        assert!(verify_signature(&bad, VECTOR_SIG).is_err());
    }

    #[test]
    fn firma_rifiutata_se_testo_invalido() {
        assert!(verify_signature(VECTOR, "untrusted comment: x\nAAAA\ntrusted comment: y\nAAAA").is_err());
    }
}
