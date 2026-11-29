use crate::popup::Popup;
use crate::services::{self, WM_BRIGHT, WM_VOLUME};
use crate::strip::Strip;
use nexora_core::hud::timeline::Timeline;
use nexora_platform::text::{self, Style};
use nexora_platform::{audio, brightness, log, sys};
use nexora_ui::gfx::Gfx;
use nexora_ui::glass::Tier;
use nexora_ui::host::Host;
use std::time::Instant;
use windows::UI::Color;
use windows::UI::Composition::{CompositionObject, CompositionStretch, SpriteVisual};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;
use windows_core::{HSTRING, Interface};
use windows_numerics::{Vector2, Vector3};

use super::layout::{box_h, box_w, clip, track_w, track_x, track_y};
use super::types::{Bar, Hud, Kind};
use super::window::CTL;

#[allow(dead_code)]
pub fn glyph_for(kind: Kind, level: f32, muted: bool) -> &'static str {
  match kind {
    Kind::Brightness => "\u{E706}",
    Kind::Volume if muted || level <= 0.0 => "\u{E74F}",
    Kind::Volume if level < 0.34 => "\u{E993}",
    Kind::Volume if level < 0.67 => "\u{E994}",
    Kind::Volume => "\u{E995}",
  }
}

impl Hud {
  pub fn create(host: &Host, glass: Option<Tier>) -> windows_core::Result<HWND> {
    unsafe {
      let hi: HINSTANCE = GetModuleHandleW(None)?.into();
      let ctl_class = w!("NacreHudCtl");
      unsafe extern "system" fn ctl_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe {
          match m {
            WM_VOLUME
            | WM_BRIGHT
            | super::types::HUD_MOUSE
            | WM_TIMER
            | super::types::STRIP_L_ENTER
            | super::types::STRIP_L_LEAVE
            | super::types::STRIP_R_ENTER
            | super::types::STRIP_R_LEAVE
            | super::types::WM_DISPLAYCHANGE
            | crate::prefs::WM_PREFS => {
              let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Hud;
              if !p.is_null() {
                (*p).on_message(m, w, l);
              }
              LRESULT(0)
            }
            _ => DefWindowProcW(h, m, w, l),
          }
        }
      }
      RegisterClassW(&WNDCLASSW {
        lpfnWndProc: Some(ctl_proc),
        hInstance: hi,
        lpszClassName: ctl_class,
        ..Default::default()
      });
      let ctl = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        ctl_class,
        w!("nacre-hud"),
        WS_POPUP,
        0,
        0,
        0,
        0,
        None,
        None,
        Some(hi),
        None,
      )?;
      CTL.store(ctl.0 as isize, std::sync::atomic::Ordering::Relaxed);
      let dpi = GetDpiForWindow(ctl).max(96) as f32 / 96.0;
      let screen = sys::screen_size();
      let tier = glass.unwrap_or_else(|| {
        let c = sys::conditions();
        if !c.transparency || c.battery_saver || c.remote_session {
          Tier::Solid
        } else {
          Tier::Full
        }
      });
      let gfx = Gfx::shared(&host.compositor)?;
      let mut bars = Vec::new();
      for (i, kind) in [Kind::Volume, Kind::Brightness].into_iter().enumerate() {
        let mut popup = Popup::new(
          &host.compositor,
          w!("NacreHudBar"),
          Some(super::window::bar_proc),
          WINDOW_EX_STYLE(0),
          crate::prefs::glass((10.0, 10.0), 22.0 * dpi, crate::prefs::Role::Dark),
        )?;
        let _ = popup.panel.set_tier(tier);
        SetWindowLongPtrW(popup.hwnd, GWLP_USERDATA, (i + 1) as isize);
        let (bw, bh) = (box_w(dpi) as i32, box_h(dpi) as i32);
        popup.set_rect(screen.0 - bw - (12.0 * dpi) as i32, (34.0 * dpi) as i32, bw, bh)?;
        popup.panel.set_radius(24.0 * dpi)?;
        let tv = host.compositor.CreateSpriteVisual()?;
        tv.SetOffset(Vector3 {
          X: 18.0 * dpi,
          Y: 10.0 * dpi,
          Z: 0.0,
        })?;
        tv.SetOpacity(0.95)?;
        popup.content.Children()?.InsertAtTop(&tv)?;
        let (track_w, track_h) = (track_w(dpi), 5.0 * dpi);
        let (tx, ty) = (track_x(dpi), track_y(dpi));
        let track = host.compositor.CreateSpriteVisual()?;
        track.SetSize(Vector2 { X: track_w, Y: track_h })?;
        track.SetOffset(Vector3 { X: tx, Y: ty, Z: 0.0 })?;
        track.SetBrush(&host.compositor.CreateColorBrushWithColor(Color {
          A: 60,
          R: 255,
          G: 255,
          B: 255,
        })?)?;
        track.SetClip(&clip(&host.compositor, track_w, track_h, track_h / 2.0)?)?;
        popup.content.Children()?.InsertAtTop(&track)?;
        let fill = host.compositor.CreateSpriteVisual()?;
        fill.SetSize(Vector2 { X: 0.0, Y: track_h })?;
        fill.SetOffset(Vector3 { X: tx, Y: ty, Z: 0.0 })?;
        fill.SetBrush(&host.compositor.CreateColorBrushWithColor(Color {
          A: 245,
          R: 255,
          G: 255,
          B: 255,
        })?)?;
        fill.SetClip(&clip(&host.compositor, track_w, track_h, track_h / 2.0)?)?;
        popup.content.Children()?.InsertAtTop(&fill)?;
        let dot = (2.4 * dpi).max(2.0);
        for k in 0..16 {
          let d = host.compositor.CreateSpriteVisual()?;
          d.SetSize(Vector2 { X: dot, Y: dot })?;
          d.SetOffset(Vector3 {
            X: tx + k as f32 * (track_w - dot) / 15.0,
            Y: ty + track_h + 7.0 * dpi,
            Z: 0.0,
          })?;
          d.SetBrush(&host.compositor.CreateColorBrushWithColor(Color {
            A: 120,
            R: 255,
            G: 255,
            B: 255,
          })?)?;
          d.SetClip(&clip(&host.compositor, dot, dot, dot / 2.0)?)?;
          popup.content.Children()?.InsertAtTop(&d)?;
        }
        let (sl, sr) = if i == 0 {
          (
            nexora_core::symbols::Sym::Speaker,
            nexora_core::symbols::Sym::SpeakerWave,
          )
        } else {
          (nexora_core::symbols::Sym::SunSmall, nexora_core::symbols::Sym::Sun)
        };
        let isz = (16.0 * dpi).round() as u32;
        let mk = |sym, x: f32| -> windows_core::Result<SpriteVisual> {
          let data = nexora_core::symbols::render(sym, isz, [255, 255, 255]);
          let surf = gfx.surface_from_bgra(isz, isz, &data)?;
          let br = host.compositor.CreateSurfaceBrushWithSurface(&surf)?;
          br.SetStretch(CompositionStretch::None)?;
          let v = host.compositor.CreateSpriteVisual()?;
          v.SetBrush(&br)?;
          v.SetSize(Vector2 {
            X: isz as f32,
            Y: isz as f32,
          })?;
          v.SetOffset(Vector3 {
            X: x,
            Y: ty + track_h / 2.0 - isz as f32 / 2.0,
            Z: 0.0,
          })?;
          v.SetOpacity(0.9)?;
          Ok(v)
        };
        let icon = mk(sl, 16.0 * dpi)?;
        let icon2 = mk(sr, bw as f32 - 16.0 * dpi - isz as f32)?;
        popup.content.Children()?.InsertAtTop(&icon)?;
        popup.content.Children()?.InsertAtTop(&icon2)?;
        let (enter, leave) = if i == 0 {
          (super::types::STRIP_L_ENTER, super::types::STRIP_L_LEAVE)
        } else {
          (super::types::STRIP_R_ENTER, super::types::STRIP_R_LEAVE)
        };
        let _ = (enter, leave);
        let strip: Option<Strip> = None;
        if let Some(s) = &strip {
          let sx = if i == 0 { 0 } else { screen.0 - 2 };
          s.place(sx, (screen.1 - bh) / 2, 2, bh);
          s.set_visible(true);
        }
        bars.push(Bar {
          kind,
          popup,
          title: tv,
          title_text: String::new(),
          fill,
          icon,
          icon2,
          time: Timeline::default(),
          shown: false,
          edge: false,
          over: false,
          strip,
        });
      }
      let mut hud = Box::new(Hud {
        hwnd: ctl,
        comp: host.compositor.clone(),
        gfx,
        t0: Instant::now(),
        dpi,
        screen,
        bars,
        dragging: None,
        last_glyph: [String::new(), String::new()],
      });
      hud.update_values(false);
      hud.update_title(0);
      hud.update_title(1);
      SetWindowLongPtrW(ctl, GWLP_USERDATA, Box::into_raw(hud) as isize);
      services::register_hud(ctl);
      crate::prefs::listen(ctl);
      log::line("hud", &format!("dibuat tier={tier:?} dpi={dpi}"));
      Ok(ctl)
    }
  }

  pub(crate) fn now(&self) -> i64 {
    self.t0.elapsed().as_millis() as i64
  }

  pub(crate) fn value_of(kind: Kind) -> Option<(f32, bool)> {
    match kind {
      Kind::Volume => {
        let v = audio::latest();
        v.available.then_some((v.level, v.muted))
      }
      Kind::Brightness => brightness::latest().map(|b| (b as f32 / 100.0, false)),
    }
  }

  fn spring(&self, obj: &CompositionObject, prop: &str, v: f32) {
    let go = || -> windows_core::Result<()> {
      let a = self.comp.CreateSpringScalarAnimation()?;
      a.SetDampingRatio(0.85)?;
      a.SetPeriod(windows::Foundation::TimeSpan { Duration: 500_000 })?;
      a.SetFinalValue(
        &windows::Foundation::PropertyValue::CreateSingle(v)?.cast::<windows::Foundation::IReference<f32>>()?,
      )?;
      obj.StartAnimation(&HSTRING::from(prop), &a)
    };
    let _ = go();
  }

  pub(crate) fn update_values(&mut self, animate: bool) {
    for i in 0..self.bars.len() {
      let kind = self.bars[i].kind;
      let Some((level, muted)) = Self::value_of(kind) else {
        continue;
      };
      let shown_level = if muted { 0.0 } else { level };
      let fill_w = track_w(self.dpi) * shown_level;
      let bar = &self.bars[i];
      if animate {
        let f: CompositionObject = bar.fill.cast().unwrap();
        self.spring(&f, "Size.X", fill_w);
      } else {
        let _ = bar.fill.SetSize(Vector2 {
          X: fill_w,
          Y: 5.0 * self.dpi,
        });
      }
      let _ = (level, muted, &self.last_glyph, kind);
    }
  }

  pub(crate) fn update_title(&mut self, i: usize) {
    let t = match self.bars[i].kind {
      Kind::Volume => {
        let n = audio::output_name();
        if n.is_empty() {
          crate::prefs::tr("Volume").to_string()
        } else {
          n
        }
      }
      Kind::Brightness => crate::prefs::tr("Layar").to_string(),
    };
    if t == self.bars[i].title_text {
      return;
    }
    let d = self.dpi;
    let style = Style {
      px: (13.0 * d).round() as i32,
      weight: 600,
    };
    let (tw, th) = text::measure(&t, &style);
    let tw = (tw + 2).min((box_w(d) - 36.0 * d) as i32);
    let Some(bmp) = text::render(&t, &style, tw, th) else {
      return;
    };
    let go = || -> windows_core::Result<()> {
      let surf = self.gfx.surface_from_bgra(bmp.w, bmp.h, &bmp.bgra)?;
      let br = self.comp.CreateSurfaceBrushWithSurface(&surf)?;
      br.SetStretch(CompositionStretch::None)?;
      self.bars[i].title.SetBrush(&br)?;
      self.bars[i].title.SetSize(Vector2 {
        X: bmp.w as f32,
        Y: bmp.h as f32,
      })
    };
    if go().is_ok() {
      self.bars[i].title_text = t;
    }
  }
}
