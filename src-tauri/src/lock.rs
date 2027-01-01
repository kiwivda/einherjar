// Lock globale fra GUI e CLI: un solo run/ripristino alla volta.
// File: %LOCALAPPDATA%\Einherjar\run.lock (pid + data). Rilasciato dal Drop.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Lock {
    path: PathBuf,
}

pub fn lock_path() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().to_string()))
        .join("Einherjar")
        .join("run.lock")
}

fn read_pid(p: &Path) -> Option<u32> {
    fs::read_to_string(p).ok()?.split_whitespace().next()?.parse().ok()
}

impl Lock {
    /// Acquisisce il lock. Err se un altro processo (o lo stesso, rientrante) lo detiene.
    pub fn acquire() -> Result<Lock, String> {
        let p = lock_path();
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("lock: {}", e))?;
        }
        for attempt in 0..2 {
            match OpenOptions::new().write(true).create_new(true).open(&p) {
                Ok(mut f) => {
                    let _ = write!(f, "{} {}", std::process::id(), crate::engine::now_iso());
                    return Ok(Lock { path: p });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    match read_pid(&p) {
                        Some(pid) if pid == std::process::id() || crate::sys::pid_alive(pid) => {
                            return Err(format!("operazione gia' in corso (PID {})", pid));
                        }
                        _ => {
                            // lock rimasto da un processo morto: si rimuove e si riprova una volta
                            let _ = fs::remove_file(&p);
                            if attempt == 1 {
                                return Err("lock non acquisibile".into());
                            }
                        }
                    }
                }
                Err(e) => return Err(format!("lock: {}", e)),
            }
        }
        Err("lock non acquisibile".into())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_esclusivo_e_rilascio() {
        let _ = fs::remove_file(lock_path());
        let l1 = Lock::acquire().expect("primo lock");
        assert!(lock_path().exists());
        let err = Lock::acquire().err().expect("secondo lock deve fallire");
        assert!(err.contains("in corso"), "{}", err);
        drop(l1);
        assert!(!lock_path().exists());
        let l2 = Lock::acquire().expect("dopo il rilascio");
        drop(l2);
    }
}
