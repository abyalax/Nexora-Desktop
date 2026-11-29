use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::types::{HUD_MOUSE, K_DOWN, K_LEAVE, K_MOVE, K_UP, WM_MOUSELEAVE};

pub static CTL: AtomicIsize = AtomicIsize::new(0);

pub fn xy_y(lp: LPARAM) -> f32 {
  (lp.0 as i16) as f32
}

pub unsafe extern "system" fn bar_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
  unsafe {
    let ctl = HWND(CTL.load(Ordering::Relaxed) as isize as *mut _);
    let idx = GetWindowLongPtrW(h, GWLP_USERDATA) as usize;
    let post = |kind: usize, y: f32| {
      let _ = PostMessageW(
        Some(ctl),
        HUD_MOUSE,
        WPARAM(((idx.saturating_sub(1)) << 8) | kind),
        LPARAM(y as isize),
      );
    };
    match m {
      WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
      WM_MOUSEMOVE if idx > 0 => {
        post(K_MOVE, xy_y(l));
        LRESULT(0)
      }
      WM_MOUSELEAVE if idx > 0 => {
        post(K_LEAVE, 0.0);
        LRESULT(0)
      }
      WM_LBUTTONDOWN if idx > 0 => {
        SetCapture(h);
        post(K_DOWN, xy_y(l));
        LRESULT(0)
      }
      WM_LBUTTONUP if idx > 0 => {
        let _ = ReleaseCapture();
        post(K_UP, xy_y(l));
        LRESULT(0)
      }
      _ => DefWindowProcW(h, m, w, l),
    }
  }
}
