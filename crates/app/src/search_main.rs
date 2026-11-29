// Shared modules (`prefs`, `popup`, `motion`) are compiled whole; Quick Search uses only part of each.
#![allow(dead_code)]
//! `nexora-search.exe`: Quick Search as its own process (ADR-0011).
//!
//! Owns the Ctrl+Space and Ctrl+Shift+Space hot keys, the search window and the clipboard history. `nexora.exe` starts
//! it with `--parent <pid>` and sends commands through [`search_client`]; settings come from `settings.cfg` and are
//! re-read each time the panel opens. Run by hand, `nexora-search.exe --mode apps` opens (or closes) that mode in the
//! running instance.

mod motion;
mod paths;
mod popup;
mod prefs;
mod search_client;
mod search_settings;
mod search_tray;
mod spotlight;

use nexora_core::launchpad::quick_ipc::{self, Command};
use nexora_platform::log;
use nexora_ui::host::Host;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{
  CreateMutexW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage};
use windows_core::HSTRING;

/// One Quick Search per config dir. `None` means another instance owns the mutex.
fn acquire() -> Option<HANDLE> {
  let name = HSTRING::from(format!("Local\\NexoraQuickSearch{}", paths::instance_suffix()));
  unsafe {
    let mutex = CreateMutexW(None, true, &name);
    let already = GetLastError() == ERROR_ALREADY_EXISTS;
    match mutex {
      Ok(h) if !already => Some(h),
      Ok(h) => {
        let _ = CloseHandle(h);
        None
      }
      Err(_) => None,
    }
  }
}

/// Quits when process `pid` ends, so a Quick Search started by `nexora.exe` never outlives it.
fn exit_with_parent(pid: u32) {
  let Ok(parent) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }) else {
    return;
  };
  let raw = parent.0 as isize;
  std::thread::spawn(move || {
    unsafe {
      WaitForSingleObject(HANDLE(raw as *mut _), INFINITE);
    }
    search_client::post_to_search(Command::Quit);
  });
}

fn pump_messages() {
  unsafe {
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
      let _ = TranslateMessage(&msg);
      DispatchMessageW(&msg);
    }
  }
}

fn main() {
  let args = quick_ipc::parse_args(std::env::args().skip(1));
  unsafe {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  }
  log::init(paths::search_log());

  let Some(_instance) = acquire() else {
    if let Some(cmd) = args.command {
      search_client::forward(cmd);
    }
    return;
  };
  if args.command == Some(Command::Quit) {
    return;
  }
  log::line("start", &format!("quick search, parent={:?}", args.parent));

  println!("Nexora Quick Search berjalan...");
  println!("Tray icon muncul di system tray (sebelah jam)");
  println!("Tekan Alt+Space untuk buka search window");
  println!("Klik tray icon untuk settings info");
  println!("Tekan Ctrl+C di terminal ini untuk quit");

  unsafe {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
  }

  prefs::init();
  let host = match Host::new() {
    Ok(h) => h,
    Err(e) => {
      log::line("host", &format!("gagal: {e}"));
      return;
    }
  };
  if let Err(e) = nexora_platform::clipboard::init() {
    log::line("clipboard", &format!("gagal: {e}"));
  }
  if let Err(e) = spotlight::init(&host.compositor) {
    log::line("spotlight", &format!("gagal: {e}"));
    return;
  }
  spotlight::init_tray();
  if let Some(pid) = args.parent {
    exit_with_parent(pid);
  }
  if let Some(cmd) = args.command {
    search_client::post_to_search(cmd);
  }

  pump_messages();

  nexora_platform::clipboard::shutdown();
  spotlight::shutdown();
  drop(host);
}
