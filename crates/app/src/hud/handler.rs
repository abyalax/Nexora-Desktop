use crate::motion;
use crate::services::{self, WM_BRIGHT, WM_VOLUME};
use nexora_core::hud::slider;
use nexora_platform::osd;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Vector3;

use super::layout::{box_w, track_w, track_x};
use super::types::{
  ENABLED, HUD_MOUSE, Hud, K_DOWN, K_ENTER, K_LEAVE, K_MOVE, K_UP, Kind, STRIP_L_ENTER, STRIP_L_LEAVE, STRIP_R_ENTER,
  STRIP_R_LEAVE, T_DWELL0, T_FIN0, T_HIDE0,
};

impl Hud {
  fn show(&mut self, i: usize) {
    if !ENABLED.load(std::sync::atomic::Ordering::Relaxed) || Self::value_of(self.bars[i].kind).is_none() {
      return;
    }
    self.update_title(i);
    let now = self.now();
    for j in 0..self.bars.len() {
      if j != i && self.bars[j].shown {
        self.bars[j].shown = false;
        self.bars[j].popup.hide();
      }
    }
    self.bars[i].time.poke(now);
    if !self.bars[i].shown {
      self.bars[i].shown = true;
      self.bars[i].popup.show();
      unsafe {
        let _ = KillTimer(Some(self.hwnd), T_FIN0 + i);
      }
      let center = Vector3 {
        X: box_w(self.dpi) - 28.0 * self.dpi,
        Y: 0.0,
        Z: 0.0,
      };
      let _ = motion::pop_in(&self.comp, self.bars[i].popup.root(), center, 0.72, 1.035, 0, 380);
    }
    self.schedule_hide(i);
  }

  fn schedule_hide(&self, i: usize) {
    if let Some(ms) = self.bars[i].time.remaining(self.now()) {
      unsafe {
        SetTimer(Some(self.hwnd), T_HIDE0 + i, (ms + 30) as u32, None);
      }
    }
  }

  fn hide_if_idle(&mut self, i: usize) {
    let now = self.now();
    if self.bars[i].shown && !self.bars[i].time.visible(now) {
      self.bars[i].shown = false;
      let center = Vector3 {
        X: box_w(self.dpi) - 28.0 * self.dpi,
        Y: 0.0,
        Z: 0.0,
      };
      let _ = motion::pop_out(&self.comp, self.bars[i].popup.root(), center, 0.8, motion::CC_CLOSE_MS);
      unsafe {
        SetTimer(Some(self.hwnd), T_FIN0 + i, motion::CC_CLOSE_MS + 40, None);
      }
    } else {
      self.schedule_hide(i);
    }
  }

  fn hold(&mut self, i: usize) {
    let held = self.dragging == Some(i) || self.bars[i].over || self.bars[i].edge;
    let now = self.now();
    self.bars[i].time.hold(held, now);
    if !held {
      self.schedule_hide(i);
    }
  }

  fn value_from_y(&self, x: f32) -> f32 {
    slider::value_at(x, track_x(self.dpi), track_w(self.dpi), false)
  }

  fn apply_drag(&self, i: usize, y: f32) {
    let v = self.value_from_y(y);
    match self.bars[i].kind {
      Kind::Volume => services::set_volume(v),
      Kind::Brightness => services::set_brightness(v),
    }
  }

  pub(crate) fn on_message(&mut self, m: u32, w: WPARAM, l: LPARAM) {
    match m {
      WM_VOLUME => {
        if ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
          osd::hide_native();
        }
        self.update_values(true);
        self.show(0);
      }
      WM_BRIGHT => {
        if ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
          osd::hide_native();
        }
        self.update_values(true);
        self.show(1);
      }
      HUD_MOUSE => {
        let (i, kind) = (w.0 >> 8, w.0 & 0xFF);
        let y = l.0 as f32;
        if i >= self.bars.len() {
          return;
        }
        match kind {
          K_MOVE => {
            if !self.bars[i].over {
              self.bars[i].over = true;
              let mut t = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE,
                hwndTrack: self.bars[i].popup.hwnd,
                dwHoverTime: 0,
              };
              unsafe {
                let _ = TrackMouseEvent(&mut t);
              }
              self.hold(i);
            }
            if self.dragging == Some(i) {
              self.apply_drag(i, y);
            }
          }
          K_DOWN => {
            self.dragging = Some(i);
            self.hold(i);
            self.apply_drag(i, y);
          }
          K_UP => {
            self.dragging = None;
            self.hold(i);
          }
          K_ENTER => {}
          K_LEAVE => {
            self.bars[i].over = false;
            self.hold(i);
          }
          _ => {}
        }
      }
      STRIP_L_ENTER | STRIP_R_ENTER => {
        let i = if m == STRIP_L_ENTER { 0 } else { 1 };
        unsafe {
          SetTimer(Some(self.hwnd), T_DWELL0 + i, 200, None);
        }
      }
      STRIP_L_LEAVE | STRIP_R_LEAVE => {
        let i = if m == STRIP_L_LEAVE { 0 } else { 1 };
        unsafe {
          let _ = KillTimer(Some(self.hwnd), T_DWELL0 + i);
        }
        self.bars[i].edge = false;
        self.hold(i);
      }
      WM_TIMER => {
        let id = w.0;
        unsafe {
          let _ = KillTimer(Some(self.hwnd), id);
        }
        match id {
          T_HIDE0 | 2 => self.hide_if_idle(id - T_HIDE0),
          T_FIN0 | 7 => {
            let i = id - T_FIN0;
            if i < self.bars.len() && !self.bars[i].shown {
              self.bars[i].popup.hide();
            }
          }
          T_DWELL0 | 4 => {
            let i = id - T_DWELL0;
            self.bars[i].edge = true;
            self.update_values(false);
            self.show(i);
            self.hold(i);
          }
          super::types::T_RECONF => {}
          _ => {}
        }
      }
      super::types::WM_DISPLAYCHANGE => {}
      crate::prefs::WM_PREFS => {
        let p = crate::prefs::glass((10.0, 10.0), 22.0 * self.dpi, crate::prefs::Role::Dark);
        for b in self.bars.iter_mut() {
          let _ = b.popup.panel.set_params(p);
        }
      }
      _ => {}
    }
  }
}
