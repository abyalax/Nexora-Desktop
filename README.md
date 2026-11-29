<p align="center">
  <img src="assets/Nexora.png" alt="nexora" width="200">
</p>

<h1 align="center">nexora</h1>

> [!IMPORTANT]
> **Disclaimer.** nexora is an independent, fan‑made project. It is **not affiliated with, endorsed by or sponsored by
> Apple Inc.** in any way. nexora uses its own names (Dock, Menubar, Menu Bar, Scene, Quick Search, Quick Panel, Crystal and so on).
> “Apple”, “macOS”, “Tahoe”, “Liquid Glass”, “Dynamic Island”, “Stage Manager”, “Mission Control”, “Spotlight”,
> “Launchpad”, “AirDrop”, “AirPlay” and related names are trademarks of Apple Inc. nexora ships no Apple code, icons,
> fonts or other assets.

<p align="center">
  <b>A modern glass desktop for Windows 11.</b><br>
  Dock · Menubar · Menu Bar · Quick Panel · Quick Search · Scene · Widgets — native, written in Rust.
</p>

<p align="center">
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Made%20with-Rust-orange?logo=rust">
  <img alt="License" src="https://img.shields.io/badge/License-PolyForm%20Noncommercial-blue">
  <img alt="Telemetry" src="https://img.shields.io/badge/data%20collected-none-success">
  <a href="https://saweria.co/kreativadev"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-Saweria-faae2b?logo=buymeacoffee&logoColor=black"></a>
</p>

<p align="center">
  <a href="#-install">Install</a> ·
  <a href="#-how-to-use-each-feature">How to use</a> ·
  <a href="#-modular-turn-off-what-you-dont-want">Modular</a> ·
  <a href="#-privacy">Privacy</a> ·
  <a href="#-built-with">Built with</a> ·
  <a href="#-build-from-source">Build</a> ·
  <a href="#-support-nexora">Support</a>
</p>

---

## ✨ What is nexora?

nexora turns Windows 11 into a clean, modern desktop:

- a magnifying **Dock** for your apps,
- a **Menubar** at the top of the screen that shows what is going on (music with live lyrics, downloads, timers, files),
- a **Menu Bar** with real app menus, Wi‑Fi and battery,
- a **Quick Panel** for toggles and sliders, **Quick Search**, **Scene**, **Overview** and desktop **Widgets**,

all drawn with a frosted glass material and springy animations.

The repository is also the in-progress Rust rewrite of `MacOS_Dock_TD` and the two Windhawk mods documented in
[`mods/README.md`](mods/README.md). The C++ sources remain as isolated reference inputs; implementation and progress
tracking live in this single native app. See [`docs/rewrite_status.md`](docs/rewrite_status.md) for the current mapping
and the remaining platform work.

It is one small native program: no Electron, no web view, no background services, no account. The Windows 11 M1
measurement recorded **22.36 MB** private memory after 30 seconds idle in an optimized build with `nexora-ctl` QA
control enabled; memory use varies with the Windows session. See [`docs/bench.md`](docs/bench.md).

<p align="center">
  <img src="assets/screenshots/desktop.png" alt="nexora desktop: Dock, Menu Bar, Menubar and widgets" width="900">
</p>

### 🆕 New in 0.4.0

- **Desktop widgets**: Clock, World Clock, Today, Month, Digital Clock, Battery and System Monitor, in the **Original** or
  **Crystal** material. Add them from a widget gallery; they snap to a tidy grid with a placeholder while you drag.
- **Capsule**: an optional floating, pill‑shaped Menubar.
- **Global scale** (100 · 125 · 150%) for the Dock, Menubar, Menu Bar and Quick Panel.
- **Quick Panel editing**: drag controls to rearrange them (neighbours slide out of the way) and drag the glass corner
  handle to resize any control — Wi‑Fi down to a single circle, sliders vertical or wide, Playing from a play button up
  to a large card.
- **Wi‑Fi**: connect to your saved networks without location access, live signal strength, and new Wi‑Fi and battery icons
  in the Menu Bar with the battery percentage inside, outside or hidden.
- **Windows** open and close with an animation; Scene cards fly in from where they sit.
- **Settings** redesigned with a floating glass sidebar, and your own image as the Menu Bar logo.
- **Own names** for every part: Dock, Menubar, Menu Bar, Scene, Quick Search, Quick Panel, Overview and App Grid.
- **Fixes**: Dock pins survive app updates (Microsoft Store and auto‑updating apps), closed apps can be removed from the
  Dock, opening apps no longer freezes nexora, the Menubar and Dock always stay above other windows, and text can no longer be
  garbled by third‑party fonts.
- **Lighter**: about a third of the memory of the previous development build.

<details>
<summary><b>In 0.3.0</b></summary>

- A brand‑new Menubar with **Play**, **Shelf** and **Timer** tabs, live lyrics, a music idle mode and download progress.
- **Send to phone**: drop files on the Menubar and scan a QR code with any Android or iPhone.
- Wi‑Fi and Bluetooth pickers, the nexora app icon and a **Buy me a coffee** button.
</details>

---

## 🧩 Modular: turn off what you don’t want

Every part of nexora is independent. Keep only the pieces you like:

| Part                    | Where to turn it off                                                            |
| ----------------------- | ------------------------------------------------------------------------------- |
| Dock                    | _Settings → Dock → Enable Dock_                                                 |
| Menubar                 | _Settings → Menubar → Enable Menubar_                                           |
| Menu Bar                | _Settings → Menu Bar → Enable Menu Bar_                                         |
| Widgets                 | Right‑click a widget → _Remove Widget_                                          |
| Scene                   | _Settings → Scene_, or the Quick Panel control                                  |
| Screen Corners          | _Settings → Screen Corners_ (set each corner to “None”)                         |
| Windows taskbar         | _Settings → General → Hide the Windows taskbar_ (turn off to keep your taskbar) |
| Window animations       | _Settings → General → Window animations_                                        |
| Recent apps in the Dock | _Settings → Dock → Recent apps_                                                 |

Use only the Dock with your normal taskbar, only the Menubar, only the Menu Bar — any mix works.

_The paths above describe the current Settings window. It is being reorganised into the sidebar described in
`docs/feature.md` (see `docs/decisions/0006-settings-window-information-architecture.md`); this table is updated when
that lands._

---

## 🚀 Install

> Requires **Windows 11** (build 22000 or newer), 64‑bit.

Download from the **[Releases](https://github.com/abyalax/Nexora-Desktop/releases)** page:

| File                       | Best for                                                                                                                                                          |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `nexora-Setup-0.4.0.exe`   | Most people. Per‑user install, **no administrator rights**, optional Start menu shortcut and “launch at sign‑in”, clean uninstall from _Windows Settings → Apps_. |
| `nexora-0.4.0-win-x64.zip` | Portable. Extract anywhere and keep `nexora.exe`, `nexora-guard.exe`, `nexora-search.exe` and the `fonts` folder **together**.                                                         |

### Installer

1. Run `nexora-Setup-0.4.0.exe`.
2. Windows SmartScreen may warn about an unsigned app: choose **More info → Run anyway** (only for files from this repository).
3. Pick the options you want (Start menu shortcut, launch at sign‑in) and finish. nexora starts.

### Portable

1. Extract the zip to a folder you keep, for example `Documents\nexora`.
2. Double‑click `nexora.exe`.Nexora Settings

### First run

- The Windows taskbar hides and the Dock appears (turn this off in _Settings → General_ if you prefer your taskbar).
- Open **Settings**: right‑click the Dock → **nexora Settings…**, or click the logo in the Menu Bar.
- Language: _Settings → General → Language_ (**English** or **Indonesia**).

### Updating from 0.3.0

Install 0.4.0 over the old version. Your settings, pinned apps and Quick Panel layout are kept.

### Quit and uninstall

- **Quit**: right‑click an empty part of the Dock (or the Start icon) → **Quit nexora**. The taskbar comes back automatically.
  If nexora is ever killed, `nexora-guard.exe` restores the taskbar and any windows it moved.
- **Uninstall**: _Windows Settings → Apps → Installed apps → nexora → Uninstall_ (installer), or quit nexora and delete the folder
  (portable). Your settings are in `%APPDATA%\nexora`; delete that folder too for a clean removal.

---

## 📖 How to use each feature

<details open>
<summary><b>🎛 Dock</b></summary>

- **Open / switch apps**: click an icon. Running apps have a dot. Hover to magnify; hover a running app for live window previews.
- **Keep / remove**: right‑click an app → _Keep in Dock_ / _Remove from Dock_. Drag icons to reorder.
- **Recent apps** you closed appear on the right; right‑click → _Remove from Dock_, or turn them off in _Settings → Dock_.
- **Close an app**: right‑click it → **Close**. **Quit nexora** appears when you right‑click an empty area or the Start icon.
- **Minimize** a window and it flies into the Dock with a **Funnel** (or **Scale**) effect.
- **App Grid** button, a **Downloads** stack and a glass **Trash** (right‑click → _Empty Trash_).
- **Custom icons**: right‑click an app → _Change icon…_.
- **Size, magnification, behaviour (Fixed · Overlay · Smart)**: _Settings → Dock_.
</details>

<details open>
<summary><b>🕳 Menubar</b></summary>

The glass pill at the top center of the screen. Choose **Menubar** (attached to the top edge) or **Capsule** (floating) in
_Settings → Menubar → Shape_.

<p align="center">
  <img src="assets/screenshots/visor-capsule.png" alt="The Menubar in the Capsule shape" width="480">
</p>

- **Hover** to peek, **rest the cursor ~0.3 s** (or click) to open the panel. Scroll the mouse wheel to switch tabs.
- **When idle**: a greeting with the time, date and battery; **music & lyrics** while a song is loaded; or just the pill.

<p align="center">
  <img src="assets/screenshots/notch-idle-greeting.png" alt="Menubar idle: greeting" width="300">
  <img src="assets/screenshots/notch-music-lyrics.png" alt="Menubar idle: music & lyrics" width="480">
</p>

- **Play tab**: song card (artwork, title, seekable progress, controls) and big **lyrics** that scroll with the song.
  Put your own `Artist - Title.lrc` files in `%APPDATA%\nexora\lyrics`, or let nexora look them up on [LRCLIB](https://lrclib.net).

<p align="center">
  <img src="assets/screenshots/notch-play.png" alt="Menubar Play tab with song card and lyrics" width="560">
</p>

- **Downloads**: Microsoft Store, Steam and browser downloads with a progress ring.
- **Shelf tab**: drag files onto the Menubar and drop them on **Keep on Shelf** · **Send** · **Copy to…** · **Open with…**.

<p align="center">
  <img src="assets/screenshots/notch-drop-zones.png" alt="Drop zones when dragging files onto the Menubar" width="480">
</p>

- **Send to phone (Android & iPhone, no app)**: drop files on **Send**, scan the QR code with your phone’s camera and tap
  **Download**. Both devices must be on the **same Wi‑Fi**; allow nexora on **Private networks** if Windows Firewall asks.

<p align="center">
  <img src="assets/screenshots/notch-send-qr.png" alt="Send to phone: QR code and progress" width="560">
</p>

- **Timer tab**: a timer next to a calendar strip with your Windows calendar events.
</details>Nexora Settings

<details open>
<summary><b>📋 Menu Bar</b></summary>

- **Logo menu**: About this PC, System Settings, Microsoft Store, nexora Settings, App Grid, Overview, Force Quit, Sleep,
  Restart, Shut Down, Lock Screen. Use your own image as the logo in _Settings → Menu Bar → Menu Bar logo_.
- **App name and menus**: the active app’s real menus (File, Edit…) when it has classic menus.
- **Right side**: battery, **Wi‑Fi**, Quick Search, Quick Panel and the clock. The Wi‑Fi icon shows live signal strength;
  the battery percentage can sit inside the icon, next to it, or be hidden (_Settings → Menu Bar_).
- **Background**: transparent (with a soft shade), light, dark or the glass material.

- **Wi‑Fi menu**: a switch, your **saved networks** (click one to connect) and live signal strength for the current one.
  Windows only lists _nearby_ networks to apps when **Location** is allowed; nexora asks with a button and never reads or
  stores your location.

</details>

<details open>
<summary><b>🎚 Quick Panel</b></summary>

- Click the two‑switch icon in the Menu Bar.
- **Wi‑Fi / Bluetooth**: click the round icon to switch on/off; click the rest to open the network / device picker.
  Bluetooth **headphones and speakers connect with one click**.
- **Display / Sound sliders**, a **sound output** button, Playing, Dark Mode, Scene, Overview, Screenshot and more.

<p align="center">
  <img src="assets/screenshots/quick-panel.png" alt="Quick Panel" width="320">
</p>

- **Edit Controls…**:
  - remove a control with **−**,
  - **drag** a control to a new place — the others slide out of the way,
  - **drag the glass corner handle** horizontally, vertically or diagonally to resize it,
  - add more from the searchable gallery.

<p align="center">
  <img src="assets/screenshots/quick-panel-edit.png" alt="Quick Panel in Edit Controls mode with resize handles and the gallery" width="820">
</p>
</details>

<details open>
<summary><b>🧱 Widgets</b></summary>

- Open the gallery from _Settings → Widgets → Add widgets_, or right‑click a widget → _Edit Widgets…_.
- **Click** a widget in the gallery to add it, or **drag** it onto the desktop; a placeholder shows the grid slot it will snap to.
- Drag widgets to move them, click one to open the matching app, right‑click → _Remove Widget_.
- Material: **Original** (solid light and dark cards) or **Crystal** (glass), in _Settings → Widgets_.
- Widgets only show the time, your calendar date, battery and CPU/memory usage. They read no personal data.

<p align="center">
  <img src="assets/screenshots/widgets-desktop.png" alt="Widgets in the Original material" width="360">
  <img src="assets/screenshots/widgets-crystal.png" alt="Widgets in the Crystal material" width="360">
</p>
</details>

<details>
<summary><b>🔍 Quick Search</b></summary>

- `Ctrl` + `Space` opens it. Type to search **Apps**, **Files**, **Actions** and **Clipboard** (switch with `Ctrl` + `1`…`4`).
- Built‑in calculator, recent files with thumbnails, file‑type filters and “Show more”.
- **Actions**: your own quick keys (_Settings → Quick Search_). **Clipboard history** is optional and kept in memory only.

<p align="center">
  <img src="assets/screenshots/quick-search.png" alt="Quick Search" width="560">
</p>
</details>

<details>
<summary><b>🎬 Scene</b></summary>

- Turn it on from the Quick Panel or _Settings → Scene_.
- Other windows become **live, tilted cards** in a side strip; click one to fly it back to the stage, Shift‑click to group.
- Click the wallpaper to tuck everything away. `Alt` + `Tab` shows nexora’s switcher while it is on.

</details>

<details>
<summary><b>🪟 Overview, App Grid, Screen Corners, HUD</b></summary>

- **Overview** (`Ctrl` + `↑`): every window and your virtual desktops at a glance.
- **App Grid** (`Ctrl` + `Shift` + `Space` or the Dock button): a full‑screen grid of installed apps.
- **Screen Corners**: move the pointer into a screen corner to run an action.
- **Volume & brightness HUD**: a glass card with your output device name.

<p align="center">
  <img src="assets/screenshots/apps.png" alt="App Grid" width="560">
</p>
</details>

<details>
<summary><b>🎨 Appearance & ⚙️ Settings</b></summary>

- _Settings → Appearance_: Auto · Light · Dark, accent color, icon style (Default · Dark · Clear · Tinted), the glass
  material (**Blur**, **Crystal** or **Black**), a separate Menubar material, blur, transparency, the **scale** of the Dock,
  Menubar, Menu Bar and Quick Panel, and an optional **icon pack** (`%APPDATA%\nexora\iconpack`, nothing is bundled).
- Settings has a floating glass sidebar with searcNexora Settingsrd buttons, English and Indonesian.
- **Quick shortcuts**: `` Alt+` `` cycles windows of the same app, `Ctrl+Alt+H` hides, `Ctrl+Alt+M` minimizes,
  `Ctrl+Alt+Q` quits the active app (_Settings → General_).

<p align="center">
  <img src="assets/screenshots/settings.png" alt="nexora Settings" width="640">
</p>
</details>

### Keyboard shortcuts

| Shortcut                   | Action                                                  |
| -------------------------- | ------------------------------------------------------- |
| `Ctrl` + `Space`           | Quick Search                                            |
| `Ctrl` + `Shift` + `Space` | App Grid                                                |
| `Ctrl` + `1` … `4`         | Inside Quick Search: Apps · Files · Actions · Clipboard |
| `Ctrl` + `↑`               | Overview                                                |
| `Alt` + `Tab`              | nexora window switcher (while Scene is on)              |
| `Esc`                      | Close the active overlay                                |

The complete guide in Indonesian is in [`docs/PANDUAN.md`](docs/PANDUAN.md).

---

## 🔒 Privacy

**nexora does not collect, store or send any data about you.** There is no telemetry, no analytics, no account and no ads.
Everything nexora knows stays on your PC, in `%APPDATA%\nexora`.

- **Lyrics** are the only internet request nexora makes on its own: if a song has no local `.lrc` file, nexora asks
  [LRCLIB](https://lrclib.net) using only the title, artist, album and length. You can turn it off (_Settings → Menubar_).
- **Send to phone** runs a tiny temporary web server on your **local network only**, under a random link, serving only the files
  you dropped. It stops when you click Done, after 15 idle minutes, or when nexora quits.
- **Read‑only, on demand**: saved Wi‑Fi network names and signal strength, Bluetooth devices, calendar events, download
  progress (file names and sizes only), and which apps use the microphone / camera. nexora never reads your location.
- **Clipboard history** is optional, text only, kept in memory for 8 hours and never written to disk.
- A keyboard hook is used **only** to catch `Alt+Tab` while Scene is on. Keystrokes are never logged or sent.
- Release builds are checked so that they contain no paths or user names from the developer’s PC.

---

## 🛠 Built with

- **[Rust](https://www.rust-lang.org)** — the whole app, in five crates.
- **[windows‑rs](https://github.com/microsoft/windows-rs)** — direct access to Win32 and WinRT APIs.
- **Windows.UI.Composition** — GPU‑composited visuals, springs and blur for the glass materials and all animations, with
  one shared graphics device for the whole app.
- **Win32 / WinRT platform APIs** — WASAPI, System Media Transport Controls, WLAN, Bluetooth, network information, WIC,
  GDI text rendering, OLE drag and drop.
- **[Inno Setup](https://jrsoftware.org/isinfo.php)** — the installer.
- Bundled font: **[Inter](https://rsms.me/inter/)** (SIL Open Font License), with Segoe UI Variable as the fallback.
  nexora never uses fonts you installed yourself, so a broken third‑party font can’t garble its text.

No Electron, no web view, no .NET runtime. Self‑written pieces include the QR‑code encoder, the LRC lyrics parser and the
small HTTP server for _Send to phone_.

---

## 🛠 Build from source

<details>
<summary><b>Step by step</b></summary>

### 1. Install the toolchain

1. Install **Rust** with [rustup](https://rustup.rs) and select the MSVC toolchain:
   ```powershell
   rustup default stable-x86_64-pc-windows-msvc
   ```
2. Install **Visual Studio Build Tools** with the workload **Desktop development with C++** (includes `link.exe` and the Windows 11 SDK).
3. Install **Git**.

### 2. Clone and build

```powershell
git clone https://github.com/abyalax/Nexora-Desktop.git
cd nexora
cargo build --release
.\target\release\nexora.exe
```

You get `nexora.exe`, `nexora-guard.exe` and `nexora-search.exe` in `target\release\`.

> **“link.exe not found”?** Install the C++ workload above, or create a local `.cargo\config.toml` that points Cargo at `rust-lld`
> and your MSVC / Windows SDK library folders. `.cargo/` is git‑ignored because it holds machine‑specific paths.

### 3. Tests and release build

```powershell
cargo test --workspace

winget install JRSoftware.InnoSetup                            # once
powershell -File installer\build-installer.ps1 -Version 0.4.0
```

The release script rebuilds nexora with local paths stripped, **refuses to continue** if a binary still contains your user
name or a local path, and writes `dist\nexora-Setup-0.4.0.exe` and `dist\nexora-0.4.0-win-x64.zip`.

### 4. Safe experiments

Run an **isolated** instance that does not touch your real settings:

```powershell
$env:NACRE_CONFIG_DIR = "$PWD\target\cfg-test"
.\target\release\nexora.exe --keep-taskbar --exit-after 30
```

Useful flags: `--keep-taskbar`, `--no-dock`, `--no-island`, `--no-hud`, `--open-settings`, `--open-widgets`,
`--exit-after <seconds>`, `--add-app <path>`, `--set-icon <app|start|launchpad> <image>`.

> With Scene on, nexora moves your real windows. Let a test instance exit normally (`--exit-after`) instead of killing it.

</details>

### Project layout

| Path                              | Contents                                                                                                   |
| --------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `crates/core`                     | Pure, unit‑tested logic: Menubar state, lyrics, QR codes, Dock layout, widgets, settings, i18n, icons        |
| `crates/platform`                 | Win32 / WinRT wrappers: windows, media, audio, Wi‑Fi, Bluetooth, downloads, icons, text, local send server |
| `crates/ui`                       | The glass materials on `Windows.UI.Composition`, the shared graphics device and live window capture        |
| `crates/app`                      | The `nexora` app: Dock, Menubar, Menu Bar, Quick Panel, Scene, Widgets, Settings; and `nexora-search`, Quick Search as its own exe |
| `crates/guard`                    | `nexora-guard`, the watchdog that restores the taskbar and moved windows                                   |
| `docs/` · `installer/` · `tools/` | Indonesian user guide, installer and release script, taskbar safety test                                   |

Internal crates are named `nexora-*`. Some runtime identifiers (settings keys, window classes, `NACRE_*` environment
variables, flags such as `--no-dock`) keep their former-codename words so existing settings and scripts keep working.

---

## ⚙️ Configuration & troubleshooting

Settings live in `%APPDATA%\nexora\settings.cfg` (plain `key=value`), next to `pins.txt` (Dock), `icons.txt` (custom icons),
`cc_layout.txt` (Quick Panel), `widgets.txt` (widget positions), `actions.txt` (Quick Search quick keys),
`stage_exclude.txt`, `lyrics\` and `nexora.log`. Set `NACRE_CONFIG_DIR` to use another folder.

- **Taskbar missing after a crash** — start `nexora.exe` and quit normally, or let `nexora-guard.exe` do it.
- **A window seems to have vanished** — Scene parked it. Start nexora again; it restores parked windows.
- **Phone can’t open the Send link** — same Wi‑Fi on both? Allow nexora in Windows Firewall for Private networks.
- **Wi‑Fi menu shows only saved networks** — Windows needs _Location_ allowed before apps can see nearby networks.
- **A hotkey does nothing** — another program owns the shortcut (see `nexora.log`).

**Known limitations**: dragging a Scene card onto the stage isn’t implemented (Shift‑click to group); Focus, Hotspot,
Nearby Sharing and Airplane mode open the matching Windows Settings page; only Bluetooth audio devices connect from the menu;
_Send to phone_ sends files, not folders; the World Clock uses fixed time zones without daylight saving; tested on Windows 11
with a single primary display.

---

## 📄 License

[PolyForm Noncommercial License 1.0.0](LICENSE.md). You may use, study, modify and share nexora for **noncommercial** purposes;
commercial use needs written permission from the copyright holder. This is a _source‑available_ license, not an OSI‑approved open
source license. The bundled **Inter** font is © The Inter Project Authors, under the SIL Open Font License 1.1
(`assets/fonts/Inter-LICENSE.txt`).

Required Notice: Copyright (c) 2026 Abdee Alfarizi

---

## ☕ Support nexora

nexora is free and built in spare time by **[kreativa.dev](https://saweria.co/kreativadev)**. If it makes your desktop nicer,
you can buy me a coffee — it keeps the project going. Terima kasih! 🙏

<p align="center">
  <a href="https://saweria.co/kreativadev">
    <img alt="Buy me a coffee on Saweria" src="https://img.shields.io/badge/%E2%98%95%20Buy%20me%20a%20coffee-saweria.co%2Fkreativadev-faae2b?style=for-the-badge">
  </a>
</p>
