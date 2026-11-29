use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::render::{LIVE, MENU_PICK, T_HIDE, row_at, set_hover};

const WM_MOUSELEAVE: u32 = 0x02A3;

pub fn xy(lp: LPARAM) -> (f32, f32) {
  ((lp.0 as i16) as f32, ((lp.0 >> 16) as i16) as f32)
}

pub unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
  unsafe {
    let target = HWND(super::render::TARGET.load(std::sync::atomic::Ordering::Relaxed) as isize as *mut _);
    match m {
      WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
      WM_MOUSEMOVE => {
        let (x, y) = xy(l);
        let mut t = TRACKMOUSEEVENT {
          cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
          dwFlags: TME_LEAVE,
          hwndTrack: h,
          dwHoverTime: 0,
        };
        let _ = TrackMouseEvent(&mut t);
        LIVE.with(|c| {
          if let Some(live) = c.borrow_mut().as_mut() {
            let hit = row_at(live, x, y).filter(|i| live.rows[*i].2.toggle.is_none());
            if hit != live.hover {
              set_hover(live, hit);
            }
          }
        });
        LRESULT(0)
      }
      WM_MOUSELEAVE => {
        LIVE.with(|c| {
          if let Some(live) = c.borrow_mut().as_mut() {
            if live.hover.is_some() {
              set_hover(live, None);
            }
          }
        });
        LRESULT(0)
      }
      WM_LBUTTONUP | WM_RBUTTONUP => {
        let (x, y) = xy(l);
        let picked = LIVE.with(|c| {
          c.borrow().as_ref().and_then(|live| {
            row_at(live, x, y).map(|i| (live.rows[i].2.id, live.rows[i].2.keep_open || live.owner_hides))
          })
        });
        if let Some((id, keep)) = picked {
          if !keep {
            nexora_platform::input::end_dismiss();
            let _ = ShowWindow(h, SW_HIDE);
          }
          let _ = PostMessageW(Some(target), MENU_PICK, WPARAM(id), LPARAM(0));
        }
        LRESULT(0)
      }
      WM_TIMER if w.0 == T_HIDE => {
        let _ = KillTimer(Some(h), T_HIDE);
        let _ = ShowWindow(h, SW_HIDE);
        LRESULT(0)
      }
      _ => DefWindowProcW(h, m, w, l),
    }
  }
}
