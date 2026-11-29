#![allow(dead_code)]
//! Link between `nexora.exe` and the standalone Quick Search (`nexora-search.exe`, ADR-0011).
//!
//! Both executables compile this file. The main app uses [`toggle`], [`toggle_mode`], [`send`] and [`ensure_running`];
//! Quick Search uses [`ask_main`], [`forward`] and [`post_to_search`]. The wire format lives in
//! `nexora_core::launchpad::quick_ipc` (tested on Linux); everything here is Win32 plumbing.

use crate::paths;
use nexora_core::launchpad::quick_ipc::{Args, Command, MainAction, spawn_args};
use nexora_core::launchpad::spotlight::Mode;
use nexora_platform::log;
use std::process::Command as Process;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, HWND_MESSAGE, PostMessageW, WM_APP};
use windows::core::{PCWSTR, w};

/// To Quick Search's control window; `WPARAM` is `Command::to_code`.
pub const WM_SEARCH_COMMAND: u32 = WM_APP + 90;
/// To the main window of `nexora.exe`; `WPARAM` is `MainAction::to_code`.
pub const WM_MAIN_ACTION: u32 = WM_APP + 91;

/// Quick Search's message-only control window (class registered in `spotlight::init`).
fn search_window() -> Option<HWND> {
  unsafe {
    FindWindowExW(Some(HWND_MESSAGE), None, w!("NexoraSpotCtl"), PCWSTR::null())
      .ok()
      .filter(|h| !h.is_invalid())
  }
}

/// The hidden main window of `nexora.exe` (class registered in `mainwin::create`).
fn main_window() -> Option<HWND> {
  unsafe {
    FindWindowW(w!("NacreMain"), PCWSTR::null())
      .ok()
      .filter(|h| !h.is_invalid())
  }
}

fn post(h: HWND, msg: u32, code: usize) -> bool {
  unsafe { PostMessageW(Some(h), msg, WPARAM(code), LPARAM(0)).is_ok() }
}

/// Posts `cmd` to the running Quick Search. False when none is running.
pub fn post_to_search(cmd: Command) -> bool {
  search_window().is_some_and(|h| post(h, WM_SEARCH_COMMAND, cmd.to_code()))
}

/// Starts `nexora-search.exe` (which exits at once if one is already running).
pub fn spawn(args: Args) -> std::io::Result<()> {
  Process::new(paths::search_exe())
    .args(spawn_args(args))
    .spawn()
    .map(|_| ())
}

/// Main app: make sure Quick Search is up so Ctrl+Space works. It exits when this process ends.
pub fn ensure_running() -> std::io::Result<()> {
  if search_window().is_some() {
    return Ok(());
  }
  spawn(Args {
    command: None,
    parent: Some(std::process::id()),
  })
}

/// Main app: deliver `cmd`, starting Quick Search first when it is not running (it applies `cmd` once it is up).
pub fn send(cmd: Command) {
  if post_to_search(cmd) || cmd == Command::Quit {
    return;
  }
  let started = spawn(Args {
    command: Some(cmd),
    parent: Some(std::process::id()),
  });
  if let Err(e) = started {
    log::line("quicksearch", &format!("nexora-search.exe gagal dijalankan: {e}"));
  }
}

pub fn toggle() {
  send(Command::Toggle(Mode::Search));
}

pub fn toggle_mode(mode: Mode) {
  send(Command::Toggle(mode));
}

pub fn quit() {
  send(Command::Quit);
}

/// Quick Search, second launch: hand `cmd` to the instance that is still starting up or already running.
pub fn forward(cmd: Command) {
  for _ in 0..40 {
    if post_to_search(cmd) {
      return;
    }
    std::thread::sleep(Duration::from_millis(50));
  }
  log::line("quicksearch", "instance utama tidak ditemukan; perintah dilewati");
}

/// Quick Search: ask `nexora.exe` to run something that needs its state (Mission, Stage, saved settings).
pub fn ask_main(action: MainAction) {
  match main_window() {
    Some(h) => {
      let _ = post(h, WM_MAIN_ACTION, action.to_code());
    }
    None => log::line("quicksearch", "nexora.exe tidak berjalan; aksi dilewati"),
  }
}

/// Main app: tell Quick Search to reload settings from settings.cfg.
pub fn reload_settings() {
  let _ = post_to_search(Command::ReloadSettings);
}
