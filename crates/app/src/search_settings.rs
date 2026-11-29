//! Settings dialog for standalone nexora-search.exe.
//! For now, settings are managed via settings.cfg directly.
//! TODO: Implement proper settings UI with Win32 controls.

pub fn show() {
  nexora_platform::log::line(
    "search_settings",
    "Settings dialog not yet implemented - edit settings.cfg directly",
  );
  nexora_platform::log::line("search_settings", "Available settings:");
  nexora_platform::log::line(
    "search_settings",
    "  search_hotkey_mod (0=none, 1=alt, 2=ctrl, 4=shift, 8=win) - default: 1 (alt)",
  );
  nexora_platform::log::line(
    "search_settings",
    "  search_hotkey_vk (virtual key code, e.g., 32=VK_SPACE) - default: 32",
  );
  nexora_platform::log::line("search_settings", "  search_transparency (0-100) - default: 88");
  nexora_platform::log::line(
    "search_settings",
    "  search_anim_speed (0=0.5x, 1=0.75x, 2=1.0x, 3=1.25x, 4=1.5x) - default: 2",
  );
  nexora_platform::log::line(
    "search_settings",
    "  search_scale (50-200, UI scale percentage) - default: 100",
  );
  nexora_platform::log::line(
    "search_settings",
    "After editing settings.cfg, quit and restart nexora-search.exe to apply changes",
  );
}
