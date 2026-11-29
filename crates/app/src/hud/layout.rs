use windows::UI::Composition::Compositor;
use windows_core::{Interface, Result};
use windows_numerics::Vector2;

pub fn box_w(dpi: f32) -> f32 {
  250.0 * dpi
}

pub fn box_h(dpi: f32) -> f32 {
  64.0 * dpi
}

pub fn track_x(dpi: f32) -> f32 {
  44.0 * dpi
}

pub fn track_w(dpi: f32) -> f32 {
  box_w(dpi) - 88.0 * dpi
}

pub fn track_y(dpi: f32) -> f32 {
  40.0 * dpi
}

pub fn clip(c: &Compositor, w: f32, h: f32, r: f32) -> Result<windows::UI::Composition::CompositionClip> {
  let g = c.CreateRoundedRectangleGeometry()?;
  g.SetSize(Vector2 { X: w, Y: h })?;
  g.SetCornerRadius(Vector2 { X: r, Y: r })?;
  let cl = c.CreateGeometricClip()?;
  cl.SetGeometry(&g)?;
  cl.cast()
}
