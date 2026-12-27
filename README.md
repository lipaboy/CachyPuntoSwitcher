# Punto Linux

A small Rust prototype for correcting accidental English/Russian keyboard
layout input on Linux. The core is independent of KDE so desktop input
integration can be added separately.

## Current scope

- Convert text by physical key position between US English and Russian ЙЦУКЕН.
- Expose a conservative correction decision API driven by a caller-provided
  dictionary lookup.
- Include a terminal demonstration for manually checking conversions.

## Run

```sh
cargo run
```

Type a sample in either layout. The demo prints both conversions; enter `:q` to
exit. Automatic word detection, dictionaries, and global input handling are
not connected yet.

## Planned components

1. **Core** (`src/lib.rs`): layout mapping and correction policy.
2. **Dictionary**: word membership by language, initially backed by local word
   lists.
3. **Input adapter**: track the current word and trigger evaluation at a word
   boundary.
4. **KDE/Wayland integration**: investigate a supported compositor or desktop
   input route before choosing an interception mechanism. Global input capture
   has permission and password-field implications, so it remains outside this
   prototype.
5. **Settings/UI**: enable or disable correction and configure behavior after
   the input path is validated.

