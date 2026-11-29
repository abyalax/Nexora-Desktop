use std::cell::RefCell;
use std::sync::atomic::AtomicIsize;
use windows::UI::Color;
use windows::UI::Composition::{Compositor, SpriteVisual};
use windows_numerics::{Vector2, Vector3};

use super::item::Item;

pub const MENU_PICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 12;
pub const MENU_CLOSE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 13;

pub static TARGET: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone, Copy, Debug)]
pub struct Card {
  pub radius: f32,
  pub pad: f32,
  pub min_w: f32,
}

pub const T_HIDE: usize = 77;

pub struct Live {
  pub rows: Vec<(f32, f32, Item)>,
  pub size: (f32, f32),
  pub hover: Option<usize>,
  pub highlight: SpriteVisual,
  pub boxes: Vec<windows::UI::Composition::ContainerVisual>,
  pub pad: f32,
  pub hl_max: Option<f32>,
  pub owner_hides: bool,
}

thread_local! {
    pub static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
}

pub fn tint(src: &[u8], rgb: [u8; 3]) -> Vec<u8> {
  let mut out = src.to_vec();
  for px in out.chunks_exact_mut(4) {
    let a = px[3] as u32;
    px[0] = (rgb[2] as u32 * a / 255) as u8;
    px[1] = (rgb[1] as u32 * a / 255) as u8;
    px[2] = (rgb[0] as u32 * a / 255) as u8;
  }
  out
}

pub fn row_at(l: &Live, x: f32, y: f32) -> Option<usize> {
  if x < 0.0 || y < 0.0 || x >= l.size.0 || y >= l.size.1 {
    return None;
  }
  l.rows
    .iter()
    .position(|(ry, rh, it)| y >= *ry && y < ry + rh && !it.separator && it.enabled)
}

pub fn set_hover(live: &mut Live, hit: Option<usize>) {
  let comp = live.highlight.Compositor().ok();
  let row_center = |i: usize| Vector3 {
    X: live.size.0 / 2.0,
    Y: live.rows[i].0 + live.rows[i].1 / 2.0,
    Z: 0.0,
  };
  if let (Some(comp), Some(old)) = (&comp, live.hover) {
    if let Some(b) = live.boxes.get(old) {
      let _ = crate::motion::hover_pop(comp, b, row_center(old), 1.0);
    }
  }
  if let (Some(comp), Some(new)) = (&comp, hit) {
    let k = crate::motion::fit_pop(crate::motion::HOVER_ROW, live.size.0 / 2.0 - live.pad, live.pad);
    if let Some(b) = live.boxes.get(new) {
      let _ = crate::motion::hover_pop(comp, b, row_center(new), k);
    }
    let _ = live.highlight.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 });
    let hc = Vector3 {
      X: live.size.0 / 2.0 - live.pad,
      Y: live.rows[new].1 / 2.0,
      Z: 0.0,
    };
    let _ = crate::motion::hover_pop(comp, &live.highlight, hc, k);
  }
  live.hover = hit;
  match hit {
    Some(i) => {
      let (ry, rh, _) = &live.rows[i];
      let _ = live.highlight.SetOffset(Vector3 {
        X: live.pad,
        Y: *ry,
        Z: 0.0,
      });
      let _ = live.highlight.SetSize(Vector2 {
        X: live.size.0 - 2.0 * live.pad,
        Y: *rh,
      });
      if let Ok(comp) = live.highlight.Compositor() {
        if let (Ok(g), Ok(clip)) = (comp.CreateRoundedRectangleGeometry(), comp.CreateGeometricClip()) {
          let r = match live.hl_max {
            Some(m) => (*rh / 2.0).min(m),
            None => (*rh / 3.0).clamp(6.0, 9.0),
          };
          let _ = g.SetSize(Vector2 {
            X: live.size.0 - 2.0 * live.pad,
            Y: *rh,
          });
          let _ = g.SetCornerRadius(Vector2 { X: r, Y: r });
          let _ = clip.SetGeometry(&g);
          let _ = live.highlight.SetClip(&clip);
        }
      }
      let _ = live.highlight.SetOpacity(1.0);
    }
    None => {
      let _ = live.highlight.SetOpacity(0.0);
    }
  }
}

pub fn rounded(
  comp: &Compositor,
  r: (f32, f32, f32, f32),
  radius: f32,
  c: Color,
) -> Result<SpriteVisual, windows::core::Error> {
  let v = comp.CreateSpriteVisual()?;
  v.SetBrush(&comp.CreateColorBrushWithColor(c)?)?;
  v.SetSize(Vector2 { X: r.2, Y: r.3 })?;
  v.SetOffset(Vector3 { X: r.0, Y: r.1, Z: 0.0 })?;
  let g = comp.CreateRoundedRectangleGeometry()?;
  g.SetSize(Vector2 { X: r.2, Y: r.3 })?;
  g.SetCornerRadius(Vector2 { X: radius, Y: radius })?;
  let clip = comp.CreateGeometricClip()?;
  clip.SetGeometry(&g)?;
  v.SetClip(&clip)?;
  Ok(v)
}
