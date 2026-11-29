//! Helper functions for drawing operations.

pub(super) fn knock_out(data: &mut [u8], w: u32, h: u32, text: &nexora_platform::icons::Bitmap) {
  let (tw, th) = (text.w as usize, text.h as usize);
  let (mut x0, mut y0, mut x1, mut y1) = (tw, th, 0usize, 0usize);
  for y in 0..th {
    for x in 0..tw {
      if text.bgra[(y * tw + x) * 4 + 3] > 24 {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
      }
    }
  }
  if x0 > x1 {
    return;
  }
  let nub = (w as f32 * 0.06).max(1.5);
  let body = w as f32 - nub - 1.0;
  let (iw, ih) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
  let ox = ((body - iw) / 2.0).round() as i32 - x0 as i32;
  let oy = ((h as f32 - ih) / 2.0).round() as i32 - y0 as i32;
  for y in 0..th {
    for x in 0..tw {
      let m = text.bgra[(y * tw + x) * 4 + 3] as u32;
      if m == 0 {
        continue;
      }
      let (dx, dy) = (x as i32 + ox, y as i32 + oy);
      if dx < 0 || dy < 0 || dx >= w as i32 || dy >= h as i32 {
        continue;
      }
      let i = ((dy as u32 * w + dx as u32) * 4) as usize;
      for c in 0..4 {
        data[i + c] = (data[i + c] as u32 * (255 - m) / 255) as u8;
      }
    }
  }
}
