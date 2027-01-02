// Win32 helpers: privilegi, processi/servizi, chiusura gentile, avvio non elevato.
use std::os::windows::process::CommandExt;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn is_admin() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut core::ffi::c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
    #[cfg(not(windows))]
    false
}

/// Esito della chiusura di un processo: distingue il PID riusato da un errore reale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KillOutcome {
    Killed,
    /// Il PID ora appartiene a un altro processo (creation time o exe diversi): niente kill.
    TargetChanged,
    AccessDenied,
    NotFound,
    Failed,
}

impl KillOutcome {
    pub fn code(&self) -> &'static str {
        match self {
            KillOutcome::Killed => "killed",
            KillOutcome::TargetChanged => "target-changed",
            KillOutcome::AccessDenied => "access-denied",
            KillOutcome::NotFound => "not-found",
            KillOutcome::Failed => "failed",
        }
    }
}

fn filetime_u64(ft: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn create_time_of(h: windows_sys::Win32::Foundation::HANDLE) -> Option<u64> {
    unsafe {
        use windows_sys::Win32::System::Threading::GetProcessTimes;
        let mut c = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let mut e = c;
        let mut k = c;
        let mut u = c;
        if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0 {
            Some(filetime_u64(c))
        } else {
            None
        }
    }
}

/// Creation time del processo (FILETIME u64): identifica univocamente un'istanza del PID.
pub fn process_create_time(pid: u32) -> Option<u64> {
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let ct = create_time_of(h);
        CloseHandle(h);
        ct
    }
}

/// Percorso completo dell'eseguibile di un processo tramite handle aperto.
fn image_of(h: windows_sys::Win32::Foundation::HANDLE) -> String {
    unsafe {
        use windows_sys::Win32::System::Threading::QueryFullProcessImageNameW;
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 {
            String::from_utf16_lossy(&buf[..len as usize])
        } else {
            String::new()
        }
    }
}

/// Identità verificata di un processo: creation time + immagine, letti con lo stesso handle.
pub fn identity_matches(pid: u32, expect_created: u64, expect_exe: &str) -> Option<bool> {
    if pid == 0 {
        return None;
    }
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut ok = true;
        if expect_created != 0 {
            match create_time_of(h) {
                Some(c) if c == expect_created => {}
                Some(_) => ok = false,
                None => {}
            }
        }
        if ok && !expect_exe.is_empty() {
            let img = image_of(h).to_lowercase();
            if !img.is_empty() && img != expect_exe.to_lowercase() {
                ok = false;
            }
        }
        CloseHandle(h);
        Some(ok)
    }
}

/// Termina il processo solo se e' ancora quello dello snapshot (stesso creation time e stesso
/// eseguibile): un solo handle per verifica e TerminateProcess, nessuna finestra TOCTOU.
pub fn terminate_verified(pid: u32, expect_created: u64, expect_exe: &str) -> KillOutcome {
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
        use windows_sys::Win32::System::Threading::{
            OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        };
        let h = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            let err = GetLastError();
            return if err == 87 || !pid_alive(pid) { KillOutcome::NotFound } else { KillOutcome::AccessDenied };
        }
        if expect_created != 0 {
            if let Some(c) = create_time_of(h) {
                if c != expect_created {
                    CloseHandle(h);
                    return KillOutcome::TargetChanged;
                }
            }
        }
        if !expect_exe.is_empty() {
            let img = image_of(h).to_lowercase();
            if !img.is_empty() && img != expect_exe.to_lowercase() {
                CloseHandle(h);
                return KillOutcome::TargetChanged;
            }
        }
        // processo gia' terminato (l'oggetto puo' restare vivo finche' qualcuno tiene un handle)
        {
            use windows_sys::Win32::System::Threading::GetExitCodeProcess;
            let mut code: u32 = 0;
            if GetExitCodeProcess(h, &mut code) != 0 && code != 259 {
                CloseHandle(h);
                return KillOutcome::NotFound;
            }
        }
        let ok = TerminateProcess(h, 1);
        let err = GetLastError();
        CloseHandle(h);
        if ok != 0 {
            KillOutcome::Killed
        } else {
            match err {
                5 | 6 => KillOutcome::AccessDenied,
                87 => KillOutcome::NotFound,
                _ => KillOutcome::Failed,
            }
        }
    }
}

/// Compat: termina senza verifica d'identita' (solo per usi interni di diagnostica).
pub fn terminate(pid: u32) -> bool {
    terminate_verified(pid, 0, "") == KillOutcome::Killed
}

struct CloseCtx {
    pid: u32,
    posted: bool,
    created: u64,
    exe: String,
    changed: bool,
}

unsafe extern "system" fn close_cb(hwnd: windows_sys::Win32::Foundation::HWND, lparam: isize) -> i32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, GW_OWNER, WM_CLOSE,
    };
    let ctx = &mut *(lparam as *mut CloseCtx);
    let mut wpid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut wpid);
    if wpid != ctx.pid || IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    if !GetWindow(hwnd, GW_OWNER).is_null() {
        return 1;
    }
    // il PID potrebbe essere stato riusato: controlla l'identita' prima di chiudere
    if ctx.created != 0 || !ctx.exe.is_empty() {
        match identity_matches(ctx.pid, ctx.created, &ctx.exe) {
            Some(true) => {}
            Some(false) => {
                ctx.changed = true;
                return 0;
            }
            None => return 0,
        }
    }
    let _ = PostMessageW(hwnd, WM_CLOSE, 0, 0);
    ctx.posted = true;
    1
}

/// Esito della chiusura gentile: ok, finestra inesistente, oppure PID cambiato.
pub enum CloseOutcome {
    Posted,
    NoWindow,
    TargetChanged,
}

/// Manda WM_CLOSE alla finestra principale del processo, solo se il processo e' ancora quello
/// dello snapshot (stesso creation time e stesso eseguibile).
pub fn close_main_window_verified(pid: u32, expect_created: u64, expect_exe: &str) -> CloseOutcome {
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;
        let mut ctx = CloseCtx { pid, posted: false, created: expect_created, exe: expect_exe.to_string(), changed: false };
        EnumWindows(Some(close_cb), &mut ctx as *mut CloseCtx as isize);
        if ctx.posted {
            CloseOutcome::Posted
        } else if ctx.changed {
            CloseOutcome::TargetChanged
        } else {
            CloseOutcome::NoWindow
        }
    }
}

/// Compat: manda WM_CLOSE senza verifica d'identita'.
pub fn close_main_window(pid: u32) -> bool {
    matches!(close_main_window_verified(pid, 0, ""), CloseOutcome::Posted)
}

// ---------------------------------------------------------------------------
// Servizi (SCM)
// ---------------------------------------------------------------------------
/// Sessione Windows di un PID (funziona anche per processi di SYSTEM, dove sysinfo fallisce).
pub fn pid_session(pid: u32) -> Option<u32> {
    unsafe {
        let mut s: u32 = 0;
        if windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId(pid, &mut s) != 0 {
            Some(s)
        } else {
            None
        }
    }
}

/// Sessione del processo corrente (di norma 1).
pub fn current_session() -> u32 {
    pid_session(std::process::id()).unwrap_or(1)
}

/// Mappa pid -> sessione via WTS (funziona anche sui processi di SYSTEM senza admin).
pub fn wts_sessions() -> std::collections::HashMap<u32, u32> {
    let mut map = std::collections::HashMap::new();
    unsafe {
        use windows_sys::Win32::System::RemoteDesktop::*;
        let mut level: u32 = 1;
        let mut pp: *mut u16 = std::ptr::null_mut();
        let mut count: u32 = 0;
        if WTSEnumerateProcessesExW(WTS_CURRENT_SERVER_HANDLE, &mut level, 0xFFFF_FFFF, &mut pp, &mut count) != 0 {
            if !pp.is_null() {
                let slice = std::slice::from_raw_parts(pp as *const WTS_PROCESS_INFO_EXW, count as usize);
                for p in slice {
                    map.insert(p.ProcessId, p.SessionId);
                }
            }
            let _ = WTSFreeMemoryExW(WTSTypeProcessInfoLevel1, pp as _, count);
        }
    }
    map
}

/// Cartella di sistema (C:\Windows\System32) dall'API, non dalla working directory.
pub fn sys_dir() -> String {
    unsafe {
        use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
        let mut buf = [0u16; 260];
        let n = GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) as usize;
        if n == 0 {
            String::from("C:\\Windows\\System32")
        } else {
            String::from_utf16_lossy(&buf[..n.min(buf.len() - 1)])
        }
    }
}

/// Percorso assoluto di un eseguibile in System32.
pub fn sys_file(name: &str) -> String {
    format!("{}\\{}", sys_dir(), name)
}

/// Percorso assoluto di powershell.exe.
pub fn powershell_exe() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    format!("{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe", root)
}

/// Apre un URL con ShellExecuteW (niente shell/cmd).
pub fn open_url_shell(url: &str) -> bool {
    unsafe {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let u = wide(url);
        let r = ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            u.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
        (r as isize) > 32
    }
}

#[derive(Clone)]
pub struct SvcInfo {
    pub name: String,
    pub display: String,
    pub running: bool,
    pub pid: u32,
}

fn to_string_wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

pub fn enum_services() -> Vec<SvcInfo> {
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let mut out = Vec::new();
        let hscm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE);
        if hscm.is_null() {
            return out;
        }
        let mut needed: u32 = 0;
        let mut returned: u32 = 0;
        let mut resume: u32 = 0;
        let mut buf: Vec<u8> = vec![0; 256 * 1024];
        let ok = EnumServicesStatusExW(
            hscm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            buf.as_mut_ptr(),
            buf.len() as u32,
            &mut needed,
            &mut returned,
            &mut resume,
            std::ptr::null(),
        );
        if ok != 0 {
            let slice = std::slice::from_raw_parts(buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, returned as usize);
            for e in slice {
                let name = to_string_wide(e.lpServiceName);
                let display = to_string_wide(e.lpDisplayName);
                let running = e.ServiceStatusProcess.dwCurrentState == SERVICE_RUNNING;
                let pid = e.ServiceStatusProcess.dwProcessId;
                out.push(SvcInfo { name, display, running, pid });
            }
        }
        CloseServiceHandle(hscm);
        out
    }
}

fn open_service(name: &str, access: u32) -> (isize, isize) {
    // ritorna (hscm, hsvc) come raw handles (null = 0)
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let hscm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT) as isize;
        if hscm == 0 {
            return (0, 0);
        }
        let wn = wide(name);
        let hsvc = OpenServiceW(hscm as _, wn.as_ptr(), access) as isize;
        (hscm, hsvc)
    }
}

pub fn service_state(name: &str) -> u32 {
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let (hscm, hsvc) = open_service(name, SERVICE_QUERY_STATUS);
        if hsvc == 0 {
            if hscm != 0 {
                CloseServiceHandle(hscm as _);
            }
            return u32::MAX;
        }
        let mut ssp: SERVICE_STATUS_PROCESS = std::mem::zeroed();
        let mut needed: u32 = 0;
        let ok = QueryServiceStatusEx(
            hsvc as _,
            SC_STATUS_PROCESS_INFO,
            &mut ssp as *mut _ as *mut u8,
            std::mem::size_of::<SERVICE_STATUS_PROCESS>() as u32,
            &mut needed,
        );
        CloseServiceHandle(hsvc as _);
        CloseServiceHandle(hscm as _);
        if ok == 0 {
            u32::MAX
        } else {
            ssp.dwCurrentState
        }
    }
}

pub fn service_start_type(name: &str) -> u32 {
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let (hscm, hsvc) = open_service(name, SERVICE_QUERY_CONFIG);
        if hsvc == 0 {
            if hscm != 0 {
                CloseServiceHandle(hscm as _);
            }
            return u32::MAX;
        }
        let mut buf = vec![0u64; 1024];
        let mut needed: u32 = 0;
        let ok = QueryServiceConfigW(
            hsvc as _,
            buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
            (buf.len() * 8) as u32,
            &mut needed,
        );
        CloseServiceHandle(hsvc as _);
        CloseServiceHandle(hscm as _);
        if ok == 0 {
            u32::MAX
        } else {
            (*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW)).dwStartType
        }
    }
}

/// Esito strutturato dello stop di un servizio: causa precisa, non un semplice booleano.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StopOutcome {
    Stopped,
    AlreadyStopped,
    NotFound,
    AccessDenied,
    /// Il servizio rifiuta il controllo di stop (non accetta richieste)
    NotAccepted,
    Timeout,
    DependsOn,
    Failed,
}

impl StopOutcome {
    pub fn code(&self) -> &'static str {
        match self {
            StopOutcome::Stopped => "stopped",
            StopOutcome::AlreadyStopped => "already-stopped",
            StopOutcome::NotFound => "svc-not-found",
            StopOutcome::AccessDenied => "access-denied",
            StopOutcome::NotAccepted => "cannot-stop",
            StopOutcome::Timeout => "stop-timeout",
            StopOutcome::DependsOn => "dependent-running",
            StopOutcome::Failed => "failed",
        }
    }
    pub fn is_ok(&self) -> bool {
        matches!(self, StopOutcome::Stopped | StopOutcome::AlreadyStopped)
    }
}

unsafe fn svc_status_now(hsvc: windows_sys::Win32::System::Services::SC_HANDLE) -> Option<u32> {
    use windows_sys::Win32::System::Services::*;
    let mut ssp: SERVICE_STATUS_PROCESS = std::mem::zeroed();
    let mut needed: u32 = 0;
    let ok = QueryServiceStatusEx(
        hsvc,
        SC_STATUS_PROCESS_INFO,
        &mut ssp as *mut _ as *mut u8,
        std::mem::size_of::<SERVICE_STATUS_PROCESS>() as u32,
        &mut needed,
    );
    if ok == 0 {
        None
    } else {
        Some(ssp.dwCurrentState)
    }
}

unsafe fn svc_has_active_dependents(hsvc: windows_sys::Win32::System::Services::SC_HANDLE) -> bool {
    use windows_sys::Win32::System::Services::*;
    let mut needed: u32 = 0;
    let mut count: u32 = 0;
    // con buffer nullo e size 0 la chiamata fallisce con ERROR_MORE_DATA se qualche dipendente e' attivo
    let ok = EnumDependentServicesW(hsvc, SERVICE_ACTIVE, std::ptr::null_mut(), 0, &mut needed, &mut count);
    ok == 0 && needed > 0
}

/// Ferma un servizio via SCM verificando ogni passo: stato iniziale, esito di ControlService,
/// attesa di STOP_PENDING fino a STOPPED (timeout in millisecondi), dipendenti attivi.
pub fn service_stop_ex(name: &str, timeout_ms: u64) -> StopOutcome {
    unsafe {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::System::Services::*;
        let hscm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if hscm.is_null() {
            return if GetLastError() == 5 { StopOutcome::AccessDenied } else { StopOutcome::NotFound };
        }
        let wn = wide(name);
        let hsvc = OpenServiceW(hscm, wn.as_ptr(), SERVICE_STOP | SERVICE_QUERY_STATUS | SERVICE_ENUMERATE_DEPENDENTS);
        if hsvc.is_null() {
            let e = GetLastError();
            CloseServiceHandle(hscm);
            return match e {
                1060 => StopOutcome::NotFound,
                5 => StopOutcome::AccessDenied,
                _ => StopOutcome::Failed,
            };
        }
        let res = match svc_status_now(hsvc) {
            Some(SERVICE_STOPPED) => StopOutcome::AlreadyStopped,
            None => StopOutcome::Failed,
            Some(_) => {
                let mut ss: SERVICE_STATUS = std::mem::zeroed();
                if ControlService(hsvc, SERVICE_CONTROL_STOP, &mut ss) == 0 {
                    let e = GetLastError();
                    match e {
                        1062 => StopOutcome::AlreadyStopped,
                        1051 => StopOutcome::DependsOn,
                        5 => StopOutcome::AccessDenied,
                        1061 | 1063 => {
                            if svc_has_active_dependents(hsvc) {
                                StopOutcome::DependsOn
                            } else {
                                StopOutcome::NotAccepted
                            }
                        }
                        _ => StopOutcome::Failed,
                    }
                } else {
                    let start = std::time::Instant::now();
                    let mut out = StopOutcome::Timeout;
                    loop {
                        match svc_status_now(hsvc) {
                            Some(SERVICE_STOPPED) => {
                                out = StopOutcome::Stopped;
                                break;
                            }
                            Some(_) => {}
                            None => {
                                out = StopOutcome::Failed;
                                break;
                            }
                        }
                        if start.elapsed().as_millis() as u64 >= timeout_ms {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(120));
                    }
                    out
                }
            }
        };
        CloseServiceHandle(hsvc);
        CloseServiceHandle(hscm);
        res
    }
}

/// Compat: true se il servizio ora e' fermo (o lo era gia').
pub fn service_stop(name: &str) -> bool {
    service_stop_ex(name, 4000).is_ok()
}

pub fn service_start(name: &str) -> bool {
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let (hscm, hsvc) = open_service(name, SERVICE_START | SERVICE_QUERY_STATUS);
        if hsvc == 0 {
            if hscm != 0 {
                CloseServiceHandle(hscm as _);
            }
            return false;
        }
        let _ = StartServiceW(hsvc as _, 0, std::ptr::null());
        let mut waited = 0;
        while waited < 100 {
            let st = service_state(name);
            if st == SERVICE_RUNNING {
                break;
            }
            if st == SERVICE_STOPPED && waited > 0 {
                // riprova una volta: alcuni servizi partono lenti
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            waited += 1;
        }
        CloseServiceHandle(hsvc as _);
        CloseServiceHandle(hscm as _);
        service_state(name) == SERVICE_RUNNING
    }
}

// ---------------------------------------------------------------------------
// Descrizione leggibile di un eseguibile (Risorse di versione, FileDescription)
// ---------------------------------------------------------------------------
/// Legge il campo FileDescription dalle risorse di versione dell'exe (es. "Microsoft Edge").
pub fn file_description(exe: &str) -> Option<String> {
    use windows_sys::Win32::Storage::FileSystem::*;
    if exe.is_empty() || !std::path::Path::new(exe).exists() {
        return None;
    }
    unsafe {
        let path = wide(exe);
        let mut handle: u32 = 0;
        let size = GetFileVersionInfoSizeW(path.as_ptr(), &mut handle);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, buf.as_mut_ptr() as *mut _) == 0 {
            return None;
        }
        // elenco traduzioni lingue/codepage
        let mut trans_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut trans_len: u32 = 0;
        let mut lang = 0x0409u16; // en-US di riserva
        let mut cp = 0x04b0u16; // Unicode
        let q = wide("\\VarFileInfo\\Translation");
        if VerQueryValueW(buf.as_ptr() as *const _, q.as_ptr(), &mut trans_ptr, &mut trans_len) != 0
            && trans_ptr.is_null() == false
            && trans_len >= 4
        {
            let p = trans_ptr as *const u16;
            let vals = std::slice::from_raw_parts(p, (trans_len / 2) as usize);
            lang = vals[0];
            cp = vals[1];
        }
        let key = wide(&format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", lang, cp));
        let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut len: u32 = 0;
        if VerQueryValueW(buf.as_ptr() as *const _, key.as_ptr(), &mut ptr, &mut len) == 0
            || ptr.is_null()
            || len == 0
        {
            return None;
        }
        // stringa UTF-16 terminata da 0 (len e' in WCHAR)
        let s = to_string_wide(ptr as *const u16).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

// ---------------------------------------------------------------------------
// Metriche: VRAM (nvidia-smi) e connessioni TCP (netstat)
// ---------------------------------------------------------------------------
/// Memoria della GPU NVIDIA in MB: (totale, usata, libera). None se nvidia-smi non risponde.
pub fn gpu_mem() -> Option<(u64, u64, u64)> {
    let smi = sys_file("nvidia-smi.exe");
    if !std::path::Path::new(&smi).exists() {
        return None;
    }
    let mut c = Command::new(&smi);
    c.args(["--query-gpu=memory.total,memory.used,memory.free", "--format=csv,noheader,nounits"]);
    c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    let out = c.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout).lines().next()?.trim().to_string();
    let nums: Vec<u64> = line.split(',').filter_map(|x| x.trim().parse::<u64>().ok()).collect();
    if nums.len() >= 3 {
        Some((nums[0], nums[1], nums[2]))
    } else {
        None
    }
}

/// Porta da "1.2.3.4:5678" o "[::1]:5678".
fn addr_port(a: &str) -> Option<u16> {
    a.rsplit(':').next()?.parse::<u16>().ok()
}

/// Connessioni TCP correnti da netstat -ano: (porta locale, porta remota, established, pid).
pub fn netstat_tcp() -> Vec<(u16, u16, bool, u32)> {
    let mut c = Command::new(sys_file("netstat.exe"));
    c.args(["-ano"]);
    c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    let mut out = Vec::new();
    if let Ok(o) = c.output() {
        let txt = String::from_utf8_lossy(&o.stdout);
        for line in txt.lines() {
            let tk: Vec<&str> = line.split_whitespace().collect();
            if tk.len() < 5 || !tk[0].starts_with("TCP") {
                continue;
            }
            let (Some(lp), Some(rp), Ok(pid)) = (addr_port(tk[1]), addr_port(tk[2]), tk[4].parse::<u32>()) else {
                continue;
            };
            let est = tk[3].eq_ignore_ascii_case("ESTABLISHED");
            out.push((lp, rp, est, pid));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Avvio processi
// ---------------------------------------------------------------------------
pub fn run_hidden(exe: &str, args: &[&str]) -> bool {
    let mut c = Command::new(exe);
    for a in args {
        c.arg(a);
    }
    c.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    c.spawn().is_ok()
}

fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inq = false;
    for ch in s.chars() {
        match ch {
            '"' => inq = !inq,
            c if c.is_whitespace() && !inq => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Vero se il processo esiste ancora (apribile con PROCESS_QUERY_LIMITED_INFORMATION).
pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        CloseHandle(h);
        true
    }
}

/// Cerca il PID di un processo per nome (senza distinzione maiuscole) nella sessione data.
pub fn wts_find(name: &str, session: u32) -> Option<u32> {
    unsafe {
        use windows_sys::Win32::System::RemoteDesktop::*;
        let want = name.to_lowercase();
        let mut level: u32 = 1;
        let mut pp: *mut u16 = std::ptr::null_mut();
        let mut count: u32 = 0;
        let mut found = None;
        if WTSEnumerateProcessesExW(WTS_CURRENT_SERVER_HANDLE, &mut level, 0xFFFF_FFFF, &mut pp, &mut count) != 0 {
            if !pp.is_null() {
                let slice = std::slice::from_raw_parts(pp as *const WTS_PROCESS_INFO_EXW, count as usize);
                for p in slice {
                    if p.SessionId != session || p.pProcessName.is_null() {
                        continue;
                    }
                    let n = to_string_wide(p.pProcessName);
                    if n.to_lowercase() == want {
                        found = Some(p.ProcessId);
                        break;
                    }
                }
            }
            let _ = WTSFreeMemoryExW(WTSTypeProcessInfoLevel1, pp as _, count);
        }
        found
    }
}

/// Avvia un eseguibile con il token dell'utente desktop (non elevato) quando Einherjar gira come admin.
/// Usa il token di explorer.exe della sessione corrente + CreateProcessWithTokenW: nessun file .cmd,
/// nessuna shell, argomenti passati come command line quotata.
pub fn launch_unelevated(exe: &str, args: &str) -> bool {
    if exe.trim().is_empty() || !std::path::Path::new(exe).is_file() {
        return false;
    }
    if !is_admin() {
        let owned = split_args(args);
        let argv: Vec<&str> = owned.iter().map(|x| x.as_str()).collect();
        return run_hidden(exe, &argv);
    }
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Security::{DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ALL_ACCESS, TOKEN_DUPLICATE, TOKEN_QUERY};
        use windows_sys::Win32::System::Threading::*;
        let pid = match wts_find("explorer.exe", current_session()) {
            Some(p) => p,
            None => return false,
        };
        let hp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hp.is_null() {
            return false;
        }
        let mut tok = std::ptr::null_mut();
        if OpenProcessToken(hp, TOKEN_DUPLICATE | TOKEN_QUERY, &mut tok) == 0 {
            CloseHandle(hp);
            return false;
        }
        let mut dup = std::ptr::null_mut();
        let ok = DuplicateTokenEx(tok, TOKEN_ALL_ACCESS, std::ptr::null(), SecurityImpersonation, TokenPrimary, &mut dup) != 0;
        CloseHandle(tok);
        CloseHandle(hp);
        if !ok {
            return false;
        }
        let mut cmd_s = format!("\"{}\"", exe);
        if !args.trim().is_empty() {
            cmd_s.push(' ');
            cmd_s.push_str(args);
        }
        let mut cmd_w = wide(&cmd_s);
        let exe_w = wide(exe);
        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok2 = CreateProcessWithTokenW(
            dup,
            LOGON_WITH_PROFILE,
            exe_w.as_ptr(),
            cmd_w.as_mut_ptr(),
            CREATE_NO_WINDOW,
            std::ptr::null(),
            std::ptr::null(),
            &si,
            &mut pi,
        ) != 0;
        if ok2 {
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
        }
        CloseHandle(dup);
        if ok2 {
            return true;
        }
        // fallback: explorer.exe (senza argomenti) oppure .cmd in una cartella per-utente
        let root = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        let explorer = format!("{}\\explorer.exe", root);
        if args.trim().is_empty() {
            return Command::new(&explorer).arg(format!("\"{}\"", exe)).spawn().is_ok();
        }
        let base = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
        let dir = base.join("Einherjar").join("run");
        let _ = std::fs::create_dir_all(&dir);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let tmp = dir.join(format!("start-{stamp}.cmd"));
        let content = format!(
            "@echo off\r\nstart \"\" \"{}\" {}\r\ndel /q \"%~f0\" >nul 2>&1\r\n",
            exe, args
        );
        if std::fs::write(&tmp, content).is_err() {
            return false;
        }
        let ok3 = Command::new(&explorer).arg(format!("\"{}\"", tmp.to_string_lossy())).spawn().is_ok();
        std::thread::sleep(std::time::Duration::from_millis(500));
        ok3
    }
}

/// Rilancia l'exe corrente chiedendo UAC (runas).
pub fn relaunch_admin() -> bool {
    unsafe {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        if exe.is_empty() {
            return false;
        }
        let verb = wide("runas");
        let file = wide(&exe);
        let r = ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
        let ok = (r as isize) > 32;
        if ok {
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(600));
                std::process::exit(0);
            });
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn identita_processo_verificata() {
        let comspec = std::env::var("ComSpec").unwrap_or_else(|_| "C:\\Windows\\System32\\cmd.exe".into());
        let mut child = Command::new(&comspec)
            .args(["/C", "ping -n 20 127.0.0.1 > nul"])
            .spawn()
            .expect("spawn cmd");
        std::thread::sleep(Duration::from_millis(300));
        let pid = child.id();
        let created = process_create_time(pid).expect("creation time");
        assert_ne!(created, 0);
        assert_eq!(identity_matches(pid, created, &comspec), Some(true));
        // PID con creation time diverso -> target changed, nessun kill
        assert_eq!(terminate_verified(pid, created + 1, ""), KillOutcome::TargetChanged);
        // stesso pid, ma eseguibile atteso diverso -> target changed
        assert_eq!(terminate_verified(pid, created, "c:\\windows\\system32\\notepad.exe"), KillOutcome::TargetChanged);
        // identita' giusta -> termina
        assert_eq!(terminate_verified(pid, created, &comspec), KillOutcome::Killed);
        let _ = child.wait();
        assert_eq!(terminate_verified(pid, created, &comspec), KillOutcome::NotFound);
    }

    #[test]
    fn stop_servizio_inesistente() {
        let o = service_stop_ex("EinherjarServizioCheNonEsiste", 500);
        assert_eq!(o.code(), "svc-not-found");
        assert!(!o.is_ok());
    }

    #[test]
    fn percorsi_di_sistema() {
        assert!(sys_dir().to_lowercase().ends_with("system32"));
        assert!(sys_file("wsl.exe").to_lowercase().ends_with("system32\\wsl.exe"));
        assert!(powershell_exe().to_lowercase().contains("powershell"));
    }

    #[test]
    fn metriche_senza_panicare() {
        // parsing porte (IPv4 e IPv6)
        assert_eq!(addr_port("127.0.0.1:445"), Some(445));
        assert_eq!(addr_port("[::1]:48010"), Some(48010));
        assert_eq!(addr_port("senza-porta"), None);
        // netstat: chiamata reale, nessun panico, righe con pid plausibile
        let conns = netstat_tcp();
        // le connessioni ESTABLISHED hanno sempre un PID; le voci in chiusura possono avere 0
        assert!(conns.iter().all(|(_, _, est, pid)| !*est || *pid > 0));
        // nvidia-smi puo' non esserci (CI): deve solo non andare in panico
        let _ = gpu_mem();
    }

}
