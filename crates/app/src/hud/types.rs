use crate::popup::Popup;
use crate::strip::Strip;
use nexora_core::hud::timeline::Timeline;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use windows::UI::Composition::{Compositor, SpriteVisual};
use windows::Win32::Foundation::HWND;

pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_DISPLAYCHANGE: u32 = 0x007E;
pub const HUD_MOUSE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 30;
pub const STRIP_L_ENTER: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 31;
pub const STRIP_L_LEAVE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 32;
pub const STRIP_R_ENTER: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 33;
pub const STRIP_R_LEAVE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 34;
pub const K_MOVE: usize = 0;
pub const K_DOWN: usize = 1;
pub const K_UP: usize = 2;
pub const K_ENTER: usize = 3;
pub const K_LEAVE: usize = 4;

pub const T_HIDE0: usize = 1;
pub const T_DWELL0: usize = 3;
pub const T_RECONF: usize = 5;
pub const T_FIN0: usize = 6;

pub static ENABLED: AtomicBool = AtomicBool::new(true);

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
  Volume,
  Brightness,
}

#[allow(dead_code)]
pub struct Bar {
  pub kind: Kind,
  pub popup: Popup,
  pub title: SpriteVisual,
  pub title_text: String,
  pub fill: SpriteVisual,
  pub icon: SpriteVisual,
  pub icon2: SpriteVisual,
  pub time: Timeline,
  pub shown: bool,
  pub edge: bool,
  pub over: bool,
  pub strip: Option<Strip>,
}

#[allow(dead_code)]
pub struct Hud {
  pub hwnd: HWND,
  pub comp: Compositor,
  pub gfx: nexora_ui::gfx::Gfx,
  pub t0: Instant,
  pub dpi: f32,
  pub screen: (i32, i32),
  pub bars: Vec<Bar>,
  pub dragging: Option<usize>,
  pub last_glyph: [String; 2],
}
