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

pub fn terminate(pid: u32) -> bool {
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = TerminateProcess(h, 1) != 0;
        CloseHandle(h);
        ok
    }
}

struct CloseCtx {
    pid: u32,
    posted: bool,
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
    let _ = PostMessageW(hwnd, WM_CLOSE, 0, 0);
    ctx.posted = true;
    1
}

/// Manda WM_CLOSE alla finestra principale del processo (se ne ha una visibile).
pub fn close_main_window(pid: u32) -> bool {
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;
        let mut ctx = CloseCtx { pid, posted: false };
        EnumWindows(Some(close_cb), &mut ctx as *mut CloseCtx as isize);
        ctx.posted
    }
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

pub fn service_stop(name: &str) -> bool {
    unsafe {
        use windows_sys::Win32::System::Services::*;
        let (hscm, hsvc) = open_service(name, SERVICE_STOP | SERVICE_QUERY_STATUS | SERVICE_ENUMERATE_DEPENDENTS);
        if hsvc == 0 {
            if hscm != 0 {
                CloseServiceHandle(hscm as _);
            }
            return false;
        }
        let mut ss: SERVICE_STATUS = std::mem::zeroed();
        let _ = ControlService(hsvc as _, SERVICE_CONTROL_STOP, &mut ss);
        let mut waited = 0;
        while waited < 100 {
            let st = service_state(name);
            if st != SERVICE_RUNNING && st != SERVICE_STOP_PENDING {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            waited += 1;
        }
        CloseServiceHandle(hsvc as _);
        CloseServiceHandle(hscm as _);
        service_state(name) != SERVICE_RUNNING
    }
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
