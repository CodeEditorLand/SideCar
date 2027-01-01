# Changelog - [`SideCar`][SideCar] 🚃

[`SideCar`][SideCar] 🚃 is our Node.js sidecar runtime - the Rust crate that
downloads the right Node binary for the host platform and spawns it with the
DNS-isolation knobs [`Mist`][Mist] 🌫️ needs. This file records what we built in
our voice, version by version. Format adapted from
[Keep a Changelog](https://keepachangelog.com/).

## [v2.1] - Full Workbench Lift (April 2026)

We brought [`SideCar`][SideCar] 🚃 up alongside the rest of the v2.1 release -
DNS knob integration with [`Mist`][Mist] 🌫️, README/CHANGELOG expansion, and
PascalCase/import-path cleanups.

### Added

- **Comprehensive CHANGELOG release history** (`8b4296c`, 2026-04-17).
- **Comprehensive README expansion** (`2ad9144`, 2026-04-05) with
  benefit-focused rewrite passes (`822fffb`, `d5c8e42`, 2026-04-04).
- **Crate-level rustdoc** rewritten benefit-first in `Library.rs` (`0f03a51`,
  2026-04-04).

### Changed

- **`LAND_DNS_SERVER` env var renamed to `Resolve`** for DNS configuration
  (`deefbb5`, 2026-04-28). User-facing knob now matches the rest of the
  project's naming style.
- **`tauri-plugin-shell` updated to 2.3** (`d58c328`, 2026-04-22).
- **Spawn-module function signatures and comments reformatted** (`752cc09`,
  2026-04-11).
- **Relative file links converted to full GitHub URLs** in the documentation
  (`850c2f1`, 2026-04-16).

### Fixed

- **[`Mist`][Mist] 🌫️ crate import-path casing** corrected (`ee84a1a`,
  2026-04-18). Followed [`Mist`][Mist] 🌫️'s `mist` → [`Mist`][Mist] 🌫️ rename.

## [v2.0] - Editor Launch (Q1 2026: [`SideCar`][SideCar] 🚃 Born)

The pivotal cycle. [`SideCar`][SideCar] 🚃 was created as a brand-new element on
**2026-03-24** to centralise the Node.js download/spawn logic that previously
lived inline in [`Mountain`][Mountain] ⛰️.

### Added

- **Initial scaffold** with two binaries (`48f7bdb`, 2026-03-24):
    - **`Download.rs`** - downloads the platform-specific Node binary on first
      run.
    - **[`SideCar`][SideCar] 🚃 binary** (`main.rs` + `Spawn.rs` +
      `Library.rs`) - spawns Node child processes with the DNS override that
      [`Mist`][Mist] 🌫️'s isolation depends on.
- **Cargo manifest** with the dependency set the sidecar surface needs: `tokio`,
  `reqwest`, `tauri-build`, `tar`, `flate2`, `zip` for the platform binary
  unpacking, plus `serde`, `colored`, `anyhow` for the tooling layer.

### Changed

- **Reset [`SideCar`][SideCar] 🚃** to remove git LFS tracking and the NODE
  binaries from version control (`48f7bdb`, 2026-03-24). Node binaries are now
  downloaded locally by developers; `.gitignore` excludes the NODE content and
  `.gitattributes` is gone.

## [v0.0] - Project Inception (March 2026)

[`SideCar`][SideCar] 🚃 didn't exist before March 2026 - the Node.js
download/spawn work used to live inline in [`Mountain`][Mountain] ⛰️. We
extracted it into its own element so the DNS-isolation handshake with
[`Mist`][Mist] 🌫️ could be a clean, testable concern instead of a buried branch
in [`Mountain`][Mountain] ⛰️'s spawn path.

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
