# Quick Search as a standalone app (ADR-0011)

## Purpose

Quick Search runs as `nexora-search.exe`. Check that it starts with `nexora.exe`, responds to the hot keys and to the
menu bar and App Grid, keeps working without `nexora.exe`, and leaves nothing behind.

## Prerequisites

- Windows 11, release build with `nexora.exe`, `nexora-guard.exe` and `nexora-search.exe` in one folder.
- `cargo build --release` builds both bins; `cargo check --workspace` passes.

## Test Steps

1. Start `nexora.exe`. In Task Manager `nexora-search.exe` appears within a few seconds. Start `nexora.exe` again: still
   one `nexora-search.exe`.
2. Press `Ctrl+Space`: Quick Search opens; again: it closes. `Ctrl+Shift+Space`: App Grid mode. `Ctrl+1…4` switch modes.
3. Click the search icon in the menu bar: opens in Search mode. Click it while open: closes. Open App Grid from the
   Dock: Apps mode.
4. Kill `nexora-search.exe` in Task Manager, click the menu bar icon: it starts again and opens.
5. Settings → Quick Search: change a quick key and the clipboard history switch, then open Quick Search: both applied.
6. Run the actions `Mission`, `Dark mode` and `Stage Manager` from Quick Search: each runs in `nexora.exe` (Mission opens,
   theme and Stage change, Settings shows the new value).
7. From a terminal: `nexora-search.exe --mode files` opens Files mode; running it again closes it. `--quit` ends it.
8. Quit `nexora.exe` from the tray: `nexora-search.exe` ends. Kill `nexora.exe` instead: it ends as well.
9. Start `nexora-search.exe` by hand (no `--parent`), then quit `nexora.exe`: it keeps running and `Ctrl+Space` works.
10. Set `NEXORA_FAIL_FEATURE=spotlight`: `nexora.exe` runs, `nexora-search.exe` is not started, `nexora.log` says why.
11. Idle for 5 minutes with Quick Search closed: no CPU wake-ups from `nexora-search.exe` beyond the app list refresh
    (QA-03); record the memory of both processes in `docs/bench.md`.

## Expected Behavior

Every step above behaves as described. `nexora-search.log` has no errors.

## Actual Behavior

_Not run. Written without a Windows build._

## Taskbar Recovery Check

- [ ] Taskbar is visible after exit
- [ ] Taskbar auto-hide setting is restored
- [ ] Work area is properly cleared

## Work Area Recovery Check

- [ ] Work area is restored to original state
- [ ] No leftover reserved space
- [ ] Apps can maximize to full screen

## Notes

Quick Search reserves no work area and hides no taskbar; the checks stay as the template requires.

## Date

_Not run._
