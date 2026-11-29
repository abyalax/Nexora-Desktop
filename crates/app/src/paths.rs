use std::path::PathBuf;

pub fn config_dir() -> PathBuf {
  if let Some(d) = std::env::var_os("NACRE_CONFIG_DIR") {
    return PathBuf::from(d);
  }
  let base = std::env::var_os("APPDATA")
    .map(PathBuf::from)
    .unwrap_or_else(std::env::temp_dir);
  let dir = base.join("nexora");
  migrate_legacy(&base.join("Nacre"), &dir);
  dir
}

fn migrate_legacy(old: &std::path::Path, new: &std::path::Path) {
  static ONCE: std::sync::Once = std::sync::Once::new();
  ONCE.call_once(|| {
    if new.exists() || !old.exists() {
      return;
    }
    let _ = std::fs::create_dir_all(new);
    for f in ["pins.txt", "settings.cfg"] {
      let _ = std::fs::copy(old.join(f), new.join(f));
    }
  });
}

/// Per-config-dir suffix for process-wide names (mutexes, events), so two copies run with `NACRE_CONFIG_DIR` set
/// do not collide.
pub fn instance_suffix() -> String {
  match std::env::var("NACRE_CONFIG_DIR") {
    Ok(d) if !d.is_empty() => {
      let mut h = 0xcbf29ce484222325u64;
      for b in d.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
      }
      format!("_{h:016x}")
    }
    _ => String::new(),
  }
}

pub fn marker() -> PathBuf {
  config_dir().join("taskbar_hidden.flag")
}

pub fn log() -> PathBuf {
  config_dir().join("nexora.log")
}

pub fn search_log() -> PathBuf {
  config_dir().join("nexora-search.log")
}

/// `nexora-search.exe` (Quick Search) next to the running executable.
pub fn search_exe() -> PathBuf {
  std::env::current_exe()
    .ok()
    .and_then(|p| p.parent().map(|d| d.join("nexora-search.exe")))
    .unwrap_or_else(|| PathBuf::from("nexora-search.exe"))
}

pub fn guard_exe() -> PathBuf {
  std::env::current_exe()
    .ok()
    .and_then(|p| p.parent().map(|d| d.join("nexora-guard.exe")))
    .unwrap_or_else(|| PathBuf::from("nexora-guard.exe"))
}
