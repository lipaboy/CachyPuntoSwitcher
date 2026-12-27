# Punto Linux

A small Rust prototype for manually converting selected text between English
and Russian keyboard layouts on Linux. The core is independent of KDE; KDE
Plasma integration is provided through its RemoteDesktop portal.

## Current scope

- Convert text by physical key position between US English and Russian ЙЦУКЕН.
- Replace selected text in place on demand with `switch-selection`.
- Keep `switch-clipboard` as a simpler clipboard-only fallback.
- Include a terminal demonstration for checking conversions.

## Run

```sh
cargo run
```

Type a sample in either layout. The demo prints both conversions; enter `:q` to
exit. Automatic word detection and correction are intentionally out of scope.

## Manual clipboard switching in KDE Plasma

The recommended shortcut replaces selected text directly in the focused app:

1. Select text in an application.
2. Trigger the registered `Punto Linux` global shortcut.
3. The selected text is converted and replaced in place. Select it again to
   switch it back.

The helper temporarily copies the selection, pastes the converted text, and
restores the previous plain-text clipboard. It sends only Ctrl+C and Ctrl+V
through KDE's RemoteDesktop portal, so the number of input events stays fixed
for long selections. KDE asks for keyboard-control permission. If the portal
returns a restore token, the helper stores it with owner-only permissions so
the shortcut does not need to ask on each run; remove
`~/.local/state/punto-linux/portal-token` and revoke Punto Linux's RemoteDesktop
permission in KDE to disable that access. The helper requires `python-dbus`,
`wl-paste`, and `wl-copy`.

Install the updated binary with `cargo install --path .`. In System Settings →
Keyboard → Shortcuts, set the command for `Punto Linux` to
`~/.cargo/bin/punto-linux switch-selection`.

## Components

1. **Core** (`src/lib.rs`): layout mapping and direction choice from the
   selected text's script.
2. **KDE adapter** (`scripts/portal_selection.py`): obtains the selection via a
   temporary copy and types the converted text through the portal.
3. **Shortcut** (`packaging/net.local.punto-linux.desktop`): launches the
   selection action through Plasma's global shortcut settings.

