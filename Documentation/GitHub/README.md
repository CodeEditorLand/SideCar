# [`SideCar`][SideCar] 🚃 - Vendored Node.js Runtime Element

[`SideCar`][SideCar] 🚃 vendors the official `Node.js` distributions for each
target triple and major version, keeps the download cache and Git LFS rules, and
launches [`Rest`][Rest] ⛱️'s server tree with the resolved runtime. It ships the
`Download`, [`SideCar`][SideCar] 🚃, and `SideCarServe` binaries over one shared
`Rust` pipeline.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Shape](#shape)
3. [Source Map](#source-map)
4. [Boundaries](#boundaries)
5. [Documentation](#documentation)
6. [Related Elements](#related-elements)
7. [Shim Compatibility](#shim-compatibility)

---

## Overview 📋

- **Deterministic layout.** Every runtime lives at `<triple>/NODE/<major>/` as
  the full official distribution. A consumer looks up a path; it does not detect
  the platform at runtime.
- **Platform and major matrices.** [`SideCar`][SideCar] 🚃 covers five target
  triples (`x86_64` and `aarch64` across `macOS`, `Linux`, and `Windows`) and
  `Node.js` majors `16` through `24`.
- **One vendoring pipeline.** `Download` and the default [`SideCar`][SideCar] 🚃
  binary run `Download::Fn`: resolve the latest patch per major from the
  `nodejs.org` index, skip entries already at the resolved version in
  `Cache.json`, download concurrently, verify against `SHASUMS256.txt`, extract,
  install, and update the cache and `.gitattributes`.
- **Server launcher.** `SideCarServe` resolves the `Node.js` binary and a tree
  holding `serve.js`, then runs
  `serve.js --port <Port> --without-connection-token` and propagates the child's
  exit status.
- **Composite assembly.** `Assembly` declares materials `Download`, `Extract`,
  and `SideCarProcess`, requires `clock` and `filesystem`, and provides
  `node-runtime` to the Land graph.

[`SideCar`][SideCar] 🚃 is a separate Element from the sidecar processes
[`Mountain`][Mountain] ⛰️ orchestrates ([`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁).
[`SideCar`][SideCar] 🚃 supplies the `Node.js` runtime those processes run on;
it is not itself an extension-host or daemon process.

---

## Shape 🧱

| Attribute        | Value                                                                                                                                                                    |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Language         | `Rust` (edition 2024)                                                                                                                                                    |
| Crate type       | Library + three binaries (`Download`, [`SideCar`][SideCar] 🚃, `SideCarServe`)                                                                                           |
| Default binary   | [`SideCar`][SideCar] 🚃 (`Vendor` verb; bare invocation runs `Vendor`)                                                                                                   |
| Workspace crates | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Hosted`, `Lexeme`                                                                                                  |
| External crates  | `anyhow`, `bbtree`, `clap`, `colored`, `env_logger`, `flate2`, `futures`, `log`, `num_cpus`, `reqwest`, `serde`, `serde_json`, `tar`, `tempfile`, `tokio`, `toml`, `zip` |
| Consumers        | [`Mountain`][Mountain] ⛰️ / [`Maintain`][Maintain] 💪🏻 build pipeline, [`Rest`][Rest] ⛱️ server tree via `SideCarServe`, [`Cocoon`][Cocoon] 🦋 runtime                    |
| Storage          | `Cache.json`, `.gitattributes`, `Temporary/`, `<triple>/NODE/<major>/`                                                                                                   |
| Build            | Land build pipeline (`Maintain Build --Variant <name>`); the crate also builds with `cargo build --release`                                                              |

### Entry Points 🚪

| Entry Point                           | Purpose                                                                                      |
| ------------------------------------- | -------------------------------------------------------------------------------------------- |
| `Download` binary                     | `Vendor` (default when bare) runs `Download::Fn`                                             |
| [`SideCar`][SideCar] 🚃 binary        | `Vendor` (default when bare) runs `Download::Fn`                                             |
| `SideCarServe` binary                 | `Serve --Tree --Node --Port` resolves the runtime and tree, runs `serve.js`, propagates exit |
| `LibrarySideCar::Download::Fn`        | The vendoring pipeline: index, cache, downloads, verification, extraction, install           |
| `LibrarySideCar::CLI::Serve::Run::Fn` | The launcher dispatcher                                                                      |
| `LibrarySideCar::Assembly`            | Composite assembly providing `node-runtime`                                                  |

---

## Source Map 🗺️

| Path                                                      | Role                                                                  |
| --------------------------------------------------------- | --------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                         | Crate root; declares `Assembly`, `Boundary`, `CLI`, `Download`        |
| `Configuration/Source/Main.rs`                            | [`SideCar`][SideCar] 🚃 binary entry                                  |
| `Configuration/Source/Bin/Download.rs`                    | `Download` binary entry                                               |
| `Configuration/Source/Serve.rs`                           | `SideCarServe` binary entry                                           |
| `Configuration/Source/CLI.rs`                             | Parser trees and dispatch declarations                                |
| `Configuration/Source/CLI/Root.rs`                        | [`SideCar`][SideCar] 🚃 clap root                                     |
| `Configuration/Source/CLI/Verb.rs`                        | `Vendor` verb                                                         |
| `Configuration/Source/CLI/Run.rs`                         | [`SideCar`][SideCar] 🚃 dispatcher                                    |
| `Configuration/Source/CLI/Version.rs`                     | Build identity                                                        |
| `Configuration/Source/CLI/Download/`                      | `Download` parser tree (`Root`, `Verb`, `Run`)                        |
| `Configuration/Source/CLI/Serve/`                         | `SideCarServe` parser tree (`Root`, `Verb`, `Run`)                    |
| `Configuration/Source/CLI/Serve/Run/Support/`             | Node, tree, and path resolution helpers                               |
| `Configuration/Source/Download.rs`                        | Vendoring pipeline entry                                              |
| `Configuration/Source/Download/Support/Layout/`           | Base directory, platform matrix, majors, `.gitattributes`             |
| `Configuration/Source/Download/Support/Network/`          | Index fetch, archive download, `SHASUMS256.txt` verification          |
| `Configuration/Source/Download/Support/Tasks/`            | Download task, extraction, cache, install                             |
| `Configuration/Source/Download/RequestTimeout.rs`         | `600 s` total request timeout                                         |
| `Configuration/Source/Download/ConnectTimeout.rs`         | `30 s` connect timeout                                                |
| `Configuration/Source/Download/Logger.rs`                 | `RUST_LOG` logger                                                     |
| `Configuration/Source/Download/LogEnvironmentVariable.rs` | `RUST_LOG` key                                                        |
| `Configuration/Source/Assembly.rs`                        | Composite assembly: materials, required keys, `node-runtime` provider |
| `Configuration/Source/Boundary.rs`                        | Product-plane boundary gate                                           |
| `Configuration/Source/Template.rs`                        | Local `S!` lexemes                                                    |
| `Configuration/Build.rs`                                  | Emits the package version and build identity                          |
| `Test/Runtime.rs`                                         | CLI, version, and serve entry gates                                   |
| `Test/Assembly.rs`                                        | Assembly test                                                         |
| `Test/Boundary.rs`                                        | Boundary test                                                         |
| `Cache.json`                                              | Download cache: `<triple>/NODE/<major>` to full version               |
| `.gitattributes`                                          | Git LFS rules for vendored binaries and `Target/` outputs             |
| `Temporary/`                                              | Archive staging; per-task temporary directories                       |
| `Source/Template.rs`                                      | Index-card template collected by `Maintain Template`                  |
| `Documentation/GitHub/`                                   | GitHub documentation: architecture, deep dive, and this index         |
| `Documentation/Rust/`                                     | Cargo doc output                                                      |

---

## Boundaries 🚧

- **Not a sidecar process.** [`SideCar`][SideCar] 🚃 is not
  [`Cocoon`][Cocoon] 🦋 or [`Air`][Air] 🪁; it supplies the `Node.js` runtime
  those processes run on and does not orchestrate them.
- **Not a runtime service.** `Download` and [`SideCar`][SideCar] 🚃 vendor;
  `SideCarServe` launches `serve.js` and exits with the child's status.
  [`SideCar`][SideCar] 🚃 has no long-running process of its own.
- **Checksum verification.** Downloads are verified against the sibling
  `SHASUMS256.txt` when the host publishes it. A missing entry or a digest
  mismatch is an error and a mismatched file is removed; a host without the file
  skips verification with a warning.
- **Fixed matrices.** Only `NODE` and the five platform rows in
  `GetPlatformMatrix::Fn` (target triples mapped from
  `Hosted::Platform::Target::Triple`) are vendored; `GetSidecarsToFetch::Fn`
  lists majors `16` through `24`. Adding a runtime, platform, or major is a
  code edit.
- **Filesystem writes.** The vendoring pipeline writes `Cache.json`,
  `.gitattributes`, `Temporary/`, and `<triple>/NODE/<major>/`. It makes no
  other filesystem writes.
- **No DNS.** [`Mist`][Mist] 🌫️ is a separate Element; [`SideCar`][SideCar] 🚃
  does not depend on [`Mist`][Mist] 🌫️ and does not configure DNS.
- **Build-time staging.** `Maintain Build` reads `NODE_VERSION`, detects the
  host target triple, and copies the host binary from this Element's
  `<triple>/NODE/<version>/` tree into [`Mountain`][Mountain] ⛰️'s Binary
  staging directory. A missing binary refuses the build.
- **Telemetry.** `Download::Fn` initializes telemetry once with `Tier::SideCar`.
  Telemetry is OTLP-only and dev-opt-in; capture is a no-op in release or when
  capture is off.
- **No generated trees.** [`SideCar`][SideCar] 🚃 has no generated source tree.
  `Target/` is Cargo build output and `Documentation/Rust/doc` is generated
  Cargo documentation.

---

## Documentation 📚

- [Architecture.md][Architecture] - module map, binary resolution, download
  system, platforms, cache, and launcher
- [Deep Dive][DeepDive] - data flow, CLI surface, integration points,
  configuration, and limits
- [Rust API Documentation](https://rust.documentation.sidecar.editor.land/)
- [Land Documentation][LandDocumentation] - complete documentation index
- [BuildPipeline][BuildPipeline] - build pipeline integration
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components

---

## Related Elements 🔌

| Element                     | Relationship                                                                                                                |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | `Maintain Build` stages the selected `Node.js` binary into [`Mountain`][Mountain]'s Binary staging directory for bundling   |
| [**Maintain**][Maintain] 💪🏻 | Build driver that reads `NODE_VERSION`, detects the target triple, and stages the sidecar binary                            |
| [**Rest**][Rest] ⛱️         | `SideCarServe` launches the `serve.js` tree that [`Rest`][Rest] produced                                                    |
| [**Cocoon**][Cocoon] 🦋     | [`Mountain`][Mountain] ⛰️ spawns [`Cocoon`][Cocoon] on the vendored `Node.js` binary                                        |
| [**Water**][Water] 💧       | Retired VS Code parity research archive excluded from the root Cargo workspace; not a dependency of [`SideCar`][SideCar] 🚃 |
| [**Mist**][Mist] 🌫️         | Separate Element; DNS isolation and local WebSocket transport; not a dependency of [`SideCar`][SideCar] 🚃                  |

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. Gated behind
> `TierShim` env var (default: `None` - zero overhead). See the [Shim
> documentation][Shim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/SideCar) |
[Report an Issue](https://github.com/CodeEditorLand/SideCar/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[DeepDive]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/DeepDive.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[LandDocumentation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/README.md
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
