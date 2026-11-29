# 0011 — Quick Search as a standalone app

Status: accepted · Scope: `crates/app` (`search_main.rs`, `search_client.rs`, `spotlight/`, `prefs.rs`),
`crates/core/src/launchpad/quick_ipc.rs`, `installer/`

## Context

Quick Search (`crates/app/src/spotlight/`, about 2,800 lines) ran inside `nexora.exe`. It owns two global hot keys,
a Composition window, the clipboard history and a file/app indexer, and it only touched the rest of the app in four
places: `toggle`, `toggle_mode`, `init`, and one action (`mission`). It shares four small modules with the main
app: `paths`, `prefs`, `motion`, `popup`.

## Decision

1. **A second binary, not a new crate.** `nexora-app` gets `[[bin]] nexora-search` (`src/search_main.rs`). The four shared
   modules are compiled into both binaries from the same files; `spotlight/` is compiled only into `nexora-search`.
   `AGENTS.md` asks for no extra crates without a reason, and a second bin needs no code to move. `default-run` stays
   `nexora`.
2. **The main app talks to it with one window message.** `search_client.rs` (compiled into both) finds the message-only
   window `NexoraSpotCtl` and posts `WM_SEARCH_COMMAND` with a `Command` code. If no instance runs, it starts
   `nexora-search.exe --mode <name> --parent <pid>`. The encoding and the command line are in
   `core/launchpad/quick_ipc.rs` and are tested on Linux.
3. **Quick Search never writes settings.** The three actions that need the main app (`mission`, `dark`, `stage`) go back
   as `WM_MAIN_ACTION` to the `NacreMain` window, which already owns `prefs::update` and Mission. Settings reach Quick
   Search through `settings.cfg`: `prefs::reload()` runs each time the panel opens (no file watcher, no timer, so no
   idle wake-ups; QA-03).
4. **Lifetime.** `nexora.exe` starts it at boot (`report("spotlight", search_client::ensure_running)`; the feature tag
   stays `spotlight` so REC-02 and `NEXORA_FAIL_FEATURE` are unchanged). With `--parent`, it exits when `nexora.exe`
   ends, including a crash. Started by hand without `--parent`, it keeps running on its own and a second launch with
   `--mode`/`--toggle` is forwarded to it.
5. **One instance** per config dir: mutex `Local\NexoraQuickSearch<suffix>`, same suffix rule as the main app.
6. **Logs** go to `nexora-search.log` next to `nexora.log`.

## Consequences

- A Quick Search crash no longer takes the Dock down, and the other way round.
- The installer ships and stops `nexora-search.exe`; the portable zip must carry it next to `nexora.exe`.
- Two processes now hold their own `Compositor`; BASE-11 must be repeated to see the memory cost.
- The Quick Search panel does not live-update if a setting changes while it is open; it picks the change up on the
  next open.
- Not built or run on Windows when this was written: see `docs/qa/quick-search-standalone.md`.
