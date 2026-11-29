#![windows_subsystem = "windows"]
// Shared modules (`prefs`, `paths`) are compiled whole; items used only by nexora-search.exe are dead here.
#![allow(dead_code)]

#[cfg(all(feature = "agent-debug", debug_assertions))]
mod agent;
mod application;
mod bootstrap;
mod controlcenter;
mod dock;
mod dynamic_island;
mod fx;
mod hotcorners;
mod hud;
mod launchpad;
mod lifecycle;
mod macshortcuts;
mod mainwin;
mod menu;
mod menubar;
mod mission;
mod motion;
mod netmenu;
mod paths;
mod popup;
mod prefs;
mod search_client;
mod services;
mod settings_win;
mod stage;
mod startup;
mod strip;
mod switcher;
mod topmost;
mod widgets;

fn main() {
  bootstrap::run();
}
