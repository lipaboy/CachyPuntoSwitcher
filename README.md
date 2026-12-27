# Punto Linux

A small Rust prototype for correcting accidental English/Russian keyboard
layout input on Linux. The core is independent of KDE so desktop input
integration can be added separately.

## Current scope

- Convert text by physical key position between US English and Russian ЙЦУКЕН.
- Switch the layout of copied text on demand with `switch-clipboard`.
- Include a terminal demonstration for checking conversions.

## Run

```sh
cargo run
```

Type a sample in either layout. The demo prints both conversions; enter `:q` to
exit. Automatic word detection and correction are intentionally out of scope.

## Manual clipboard switching in KDE Plasma

The initial shortcut workflow uses the Wayland clipboard, so it works without
global keyboard capture or synthetic key presses:

1. Select the text in an application and copy it (`Ctrl+C`).
2. Trigger the registered `Punto Linux: switch clipboard layout` global action.
3. Paste the converted text (`Ctrl+V`).

Install the binary with `cargo install --path .`. In System Settings → Keyboard
→ Shortcuts, choose **Add New → Command or Script**, name it `Punto Linux`, and
set the command to `~/.cargo/bin/punto-linux switch-clipboard`. Assign a
shortcut of your choice. The action only changes the clipboard; paste remains a
separate key press. `wl-paste` and `wl-copy` from `wl-clipboard` must be
installed. The desktop entry in `packaging/` is provided for desktop launchers;
Plasma may not list it as a ready-made shortcut action automatically.

## Planned components

1. **Core** (`src/lib.rs`): layout mapping and correction policy.
2. **Dictionary**: word membership by language, initially backed by local word
   lists.
3. **KDE shortcut**: invoke the clipboard action through Plasma's global
   shortcut settings.
4. **Settings/UI**: add a small tray/configuration interface if useful.

