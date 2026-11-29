use nexora_platform::icons::Bitmap;

#[allow(dead_code)]
pub fn center(b: &Bitmap) -> Option<Bitmap> {
  let (w, h) = (b.w as usize, b.h as usize);
  let (mut minx, mut miny, mut maxx, mut maxy) = (w, h, 0usize, 0usize);
  for y in 0..h {
    for x in 0..w {
      if b.bgra[(y * w + x) * 4 + 3] > 8 {
        minx = minx.min(x);
        maxx = maxx.max(x);
        miny = miny.min(y);
        maxy = maxy.max(y);
      }
    }
  }
  if minx > maxx || miny > maxy {
    return None;
  }
  let (gw, gh) = (maxx - minx + 1, maxy - miny + 1);
  let mut out = vec![0u8; w * h * 4];
  let (ox, oy) = ((w - gw) / 2, (h - gh) / 2);
  for y in 0..gh {
    for x in 0..gw {
      let s = ((miny + y) * w + minx + x) * 4;
      let d = ((oy + y) * w + ox + x) * 4;
      out[d..d + 4].copy_from_slice(&b.bgra[s..s + 4]);
    }
  }
  Some(Bitmap {
    w: b.w,
    h: b.h,
    bgra: out,
  })
}
