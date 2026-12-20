# **SideCar**

**Plane / Owner** - Product plane, owner `SideCar`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/SideCar" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/SideCar?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/SideCar?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/SideCar?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/SideCar" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/SideCar?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/SideCar?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/SideCar?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/SideCar" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/SideCar?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/SideCar?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/SideCar?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/SideCar" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/SideCar/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/SideCar/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/SideCar/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

Prebuilt `Node.js` Sidecar for `Land` 🚃

> **`VS Code` ships one `Node.js` binary and detects the platform at runtime,
> with fallback chains that fail in edge cases - `Alpine Linux`, custom `glibc`
> versions, `ARM` configurations. `SideCar` vendors the exact `Node.js`
> distribution for each target triple and major version ahead of time, so
> `Cocoon` always gets the binary that matches the host. No runtime detection,
> no fallback chains, no surprises.**

_"The right binary, for the right platform, at the right time."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/SideCar/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.95+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![Node.js](https://img.shields.io/badge/Node.js-16--24-339933.svg)](https://nodejs.org/)

**[`Rust` API Documentation](https://rust.documentation.sidecar.editor.land/)**
📖

---

## Overview 📋

**`SideCar`** is the prebuilt `Node.js` sidecar repository for the **`Land`**
Code Editor. It vendors full `Node.js` distributions under a deterministic
layout - `<target-triple>/NODE/<major>/` - so **`Cocoon`**, `Land`'s `Node.js`
extension host, receives the exact runtime binary that matches the target
platform and major version. `SideCar` replaces runtime detection and fallback
chains with a single lookup at build or launch time.

`VS Code` ships one `Node.js` binary and detects the platform at runtime - a
strategy that breaks on `Alpine Linux`, custom `glibc` versions, and `ARM`
configurations. `SideCar` eliminates this class of failure by vendoring the
official distribution per target triple and major version, and by owning the
launcher that starts a `Rest`-built server tree with the vendored runtime.

The crate ships three binaries over one shared pipeline:

- **`Download`** - the vendoring tool: resolves the latest patch for each
  requested major, downloads the official archives concurrently, extracts them
  into the target-triple layout, and updates `Cache.json` and `.gitattributes`.
- **`SideCar`** - the Element's default binary: runs the same vendoring pipeline
  as `Download` through `SideCar::Download::Fn`.
- **`SideCarServe`** - the node-server launcher: resolves the `Node.js` binary
  (`--Node`, `Node` environment variable, the vendored
  `NODE/<version>/bin/node`, or `node` on `PATH`) and runs `serve.js` from a
  tree with `--Port <port> --without-connection-token`.

**`SideCar` is engineered to:**

1. **Provide Portable Runtimes** - Ship vendored `Node.js` distributions that
   eliminate user dependency requirements and system-`Node.js` coupling.
2. **Enable Deterministic Layout** - Organize binaries by target triple and
   major version (`<triple>/NODE/<major>/`) for build-time and launch-time
   selection with no runtime detection.
3. **Support Multiple Platforms** - Cover `macOS`, `Linux`, and `Windows` on
   `x86_64` and `aarch64` - five target triples across `Node.js` majors 16-24.
4. **Automate Vendoring** - Fetch, resolve, cache and `Git LFS`-track the
   official distributions through one `Rust` pipeline.
5. **Launch the Served Workbench** - Start `Rest server`'s `serve.js` tree with
   the vendored `Node.js` through `SideCarServe`.

---

## Key Features 🚃

**Deterministic Layout** - Every runtime lives at `<triple>/NODE/<major>/` (for
example `aarch64-apple-darwin/NODE/24/`), as the full official distribution:
`bin/`, `include/`, `lib/`, `share/`, `CHANGELOG.md`, `LICENSE` and `README.md`.
A consumer looks up a path; it never guesses.

**Platform Matrix** - Five target triples, each with its `nodejs.org` download
identifier and archive format:

| Target triple               | Download identifier | Archive  |
| --------------------------- | ------------------- | -------- |
| `x86_64-pc-windows-msvc`    | `win-x64`           | `zip`    |
| `x86_64-unknown-linux-gnu`  | `linux-x64`         | `tar.gz` |
| `aarch64-unknown-linux-gnu` | `linux-arm64`       | `tar.gz` |
| `x86_64-apple-darwin`       | `darwin-x64`        | `tar.gz` |
| `aarch64-apple-darwin`      | `darwin-arm64`      | `tar.gz` |

**Major Version Matrix** - `NODE` majors 16 through 24 are vendored
(`GetSidecarsToFetch`). Each major resolves to the latest patch release from the
`nodejs.org` version index, so a new patch is picked up on the next vendoring
run without editing a pinned version.

**`Cache.json`** - Maps `<triple>/NODE/<major>` (for example
`x86_64-pc-windows-msvc/NODE/24`) to the full version last downloaded. A task
whose resolved latest version equals the cached version is skipped; a newer
patch is scheduled as an update.

**Concurrent Downloads** - `Download` uses `Tokio` to fetch multiple runtime
archives in parallel from `nodejs.org/dist/`. One shared HTTP client carries a
30-second connect timeout and a 600-second total request timeout, and the body
is streamed to disk with an expected-length check so a partial download is never
mistaken for a complete file.

**`Git LFS` Bookkeeping** - `UpdateGitattributes` creates `.gitattributes` or
appends missing rules for `**/NODE/**/bin/node`, `node.exe`, `npm`, `npx`,
`corepack` (and their Windows spellings) plus the `Target/` binaries, so the
vendored runtimes stay in LFS and the repository stays lean.

**`SideCarServe` Launcher** - `SideCarServe` starts the node-served workbench:
`Serve --Tree <dir>` (or `LandTree`, or the current directory when it holds
`serve.js`), `--Node <path>` (or the `Node` environment variable, or the
vendored highest-major `NODE/<version>/bin/node` for the current triple, or
`node` on `PATH`), and `--Port <port>` (or `Port`, default `8145`). It runs
`serve.js --port <port> --without-connection-token` in the tree and propagates
the child's exit status.

**DNS Isolation Resource** - `Resource/dns-override.js` redirects `Node.js` DNS
resolution to the embedded `Hickory` server: it reads `Resolve` (default
`127.0.0.1:5380`), calls `dns.setServers`, overrides the default resolver, and
patches `dns.lookup` so `http`/`https` use the same path.
`Configuration/Build.rs` watches the resource so a change triggers a rebuild.

**Composite Assembly** - `Assembly` declares the Element's materials
(`Download`, `Extract`, `SideCarProcess`), requires `clock` and `filesystem`,
and provides `node-runtime` to the Land graph.

**Honest Refusal** - Checksum verification of downloads is **not performed
today**; download or extraction failures propagate as `anyhow` errors and the
pipeline exits non-zero. `SideCarServe` refuses a tree without `serve.js` (exit
2), a missing `Node.js` binary (exit 1), and propagates a failing child.

---

## Core Architecture Principles 🏗️

| Principle                   | Description                                                                                                                                      | Key Components                                               |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------ |
| **Deterministic Delivery**  | Path is identity: `<triple>/NODE/<major>/` names the exact runtime. No runtime detection, no fallback chains.                                    | Target-triple directories, `Cache.json`                      |
| **Offline-First Vendoring** | `Download` populates the layout once; `Cache.json` skips majors already at the resolved latest patch.                                            | `Download::Fn`, `DownloadCache`, `ResolveLatestPatchVersion` |
| **Platform Completeness**   | Cover every target triple `Land` ships on - five triples across macOS, Linux and Windows on `x86_64` and `aarch64`.                              | `GetPlatformMatrix`                                          |
| **Version Resolution**      | A major version resolves to the latest patch from the official index; nothing is hand-pinned.                                                    | `FetchNodeVersions`, `ResolveLatestPatchVersion`             |
| **Launcher Owns Selection** | `SideCarServe` is the one place that resolves which `Node.js` runs a server tree, in a documented order.                                         | `Serve.rs` (`Node`, `Tree`, `Vendored`)                      |
| **Refusal Over Guess**      | A missing tree, missing binary or failing child is reported by name and exit status; checksum verification is documented as absent, not implied. | `Serve.rs`, `Download.rs`                                    |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef sidecar  fill:#d0d8ff,stroke:#4a6fa5,stroke-width:2px,color:#001050;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;
    classDef storage  fill:#cce8ff,stroke:#2980b9,stroke-width:1px,color:#003050;
    classDef launcher fill:#e8ffe8,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef consumer fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;

    subgraph SOURCES["External Sources"]
        NodeIndex["nodejs.org/dist/index.json<br/>major → latest patch"]:::external
        NodeDist["nodejs.org/dist/<version>/<archive>"]:::external
    end

    subgraph VENDOR["Download / SideCar - vendoring pipeline"]
        Download["Download::Fn<br/>resolve / fetch / extract"]:::sidecar
        Cache["Cache.json<br/><triple>/NODE/<major> → version"]:::storage
        LFS[".gitattributes<br/>Git LFS rules"]:::storage
        Temp["Temporary/<br/>archive staging"]:::storage
        Download --> Cache
        Download --> LFS
        Download --> Temp
    end

    subgraph LAYOUT["Target-Triple Layout"]
        DarwinARM["aarch64-apple-darwin/NODE/16..24/"]:::storage
        DarwinX86["x86_64-apple-darwin/NODE/16..24/"]:::storage
        LinuxX86["x86_64-unknown-linux-gnu/NODE/16..24/"]:::storage
        LinuxARM["aarch64-unknown-linux-gnu/NODE/16..24/"]:::storage
        WinX86["x86_64-pc-windows-msvc/NODE/16..24/"]:::storage
    end

    subgraph LAUNCH["SideCarServe - node-server launcher"]
        ResolveNode["Node - --node / Node / vendored / PATH"]:::launcher
        ResolveTree["Tree - --tree / LandTree / cwd"]:::launcher
        Spawn["spawn serve.js --port --without-connection-token"]:::launcher
        ResolveNode --> Spawn
        ResolveTree --> Spawn
    end

    subgraph CONSUMERS["Consumers"]
        RestTree["Rest server tree<br/>serve.js + out/"]:::consumer
        Cocoon["Cocoon - extension host"]:::consumer
        Mountain["Mountain - spawns Node"]:::consumer
        DNS["Resource/dns-override.js<br/>Resolve → Hickory DNS"]:::consumer
    end

    NodeIndex --> Download
    NodeDist --> Download
    Download --> LAYOUT
    LAYOUT --> ResolveNode
    RestTree --> ResolveTree
    Spawn --> RestTree
    LAYOUT --> Mountain
    Mountain --> Cocoon
    DNS --> Mountain
```

**Connection paths:**

| Path                              | Protocol / Mechanism         | Use Case                                                          |
| --------------------------------- | ---------------------------- | ----------------------------------------------------------------- |
| `nodejs.org` → `Download` 🚃       | HTTPS (`reqwest`)            | Version index and archive fetch                                   |
| `Download` 🚃 → layout directories | Archive extraction           | `zip` / `tar.gz` extracted to `<triple>/NODE/<major>/`            |
| `Download` 🚃 → `Cache.json`       | `serde_json`                 | Resolved version per `<triple>/NODE/<major>`                      |
| `Download` 🚃 → `.gitattributes`   | File write                   | Appends missing Git LFS rules for binaries                        |
| layout → `SideCarServe` 🚃         | File-system read             | Picks the vendored highest-major `Node.js` for the current triple |
| `SideCarServe` 🚃 → `serve.js`     | Process spawn                | Runs the `Rest server` tree with `--port` and no connection token |
| `Assembly` 🚃 → `Mountain` ⛰️      | Composite `node-runtime` key | Provides the runtime to the Land assembly graph                   |
| `Resource/dns-override.js` → Node | Preload / `require`          | Redirects DNS to the embedded `Hickory` server via `Resolve`      |

---

## Key Components 🧩

| Component         | Path                               | Description                                                                                                                        |
| ----------------- | ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Download Pipeline | `Configuration/Source/Download.rs` | The vendoring pipeline: platform matrix, version resolution, cache, concurrent downloads, extraction, LFS bookkeeping, unit tests. |
| Binary Entry      | `Configuration/Source/Main.rs`     | `SideCar` binary entry: delegates to `SideCar::Download::Fn`; reports a fatal error with exit status 1.                            |
| Server Launcher   | `Configuration/Source/Serve.rs`    | `SideCarServe`: resolves `Node.js` and tree, runs `serve.js`, propagates exit status.                                              |
| Library           | `Configuration/Source/Library.rs`  | Declares the crate's modules (`Assembly`, `Download`); no `main`.                                                                  |
| Assembly          | `Configuration/Source/Assembly.rs` | `Composite::Assembly`: materials, required keys (`clock`, `filesystem`) and provided key (`node-runtime`).                         |
| Template          | `Configuration/Source/Template.rs` | Local `S!` lexeme for the crate's TOML manifest reads.                                                                             |
| Build Script      | `Configuration/Build.rs`           | Bakes `CARGO_PKG_VERSION` and watches `Resource/dns-override.js`.                                                                  |
| DNS Override      | `Resource/dns-override.js`         | Shared `Node.js` resource that redirects DNS to the embedded `Hickory` server (`Resolve`, default `127.0.0.1:5380`).               |
| Cache             | `Cache.json`                       | Download cache: `<triple>/NODE/<major>` → full version (majors 16-24).                                                             |
| Git Attributes    | `.gitattributes`                   | `Git LFS` pointer rules for vendored binaries and `Target/` outputs; managed by `Download`.                                        |
| Assembly Test     | `Test/Assembly.rs`                 | Assembly contract test.                                                                                                            |

---

## Project Structure 🗺️

```text
Element/SideCar/
├── Configuration/
│   ├── Build.rs                 # Version bake + Resource watch
│   └── Source/
│       ├── Library.rs           # Crate root (Assembly, Download)
│       ├── Main.rs              # `SideCar` binary entry (runs Download::Fn)
│       ├── Download.rs          # Vendoring pipeline + unit tests
│       ├── Serve.rs             # `SideCarServe` launcher
│       ├── Assembly.rs          # Composite assembly
│       └── Template.rs          # Local S! lexeme
├── Resource/
│   └── dns-override.js          # DNS redirection to the embedded Hickory server
├── aarch64-apple-darwin/
│   └── NODE/
│       ├── 22/                  # bin/ include/ lib/ share/ CHANGELOG.md LICENSE README.md
│       └── 24/
├── aarch64-unknown-linux-gnu/
│   └── NODE/
│       ├── 22/
│       └── 24/
├── x86_64-apple-darwin/
│   └── NODE/
│       ├── 22/
│       └── 24/
├── x86_64-pc-windows-msvc/
│   └── NODE/
│       ├── 22/
│       └── 24/
├── x86_64-unknown-linux-gnu/
│   └── NODE/
│       ├── 22/
│       └── 24/
├── Temporary/                   # Download staging (cleaned after extraction)
├── Target/                      # Cargo build output
├── Test/
│   └── Assembly.rs              # Assembly contract test
├── Documentation/
│   ├── GitHub/                  # Architecture.md, DeepDive.md
│   └── Rust/                    # Cargo doc output
├── Cache.json                   # Resolved version per <triple>/NODE/<major>
├── .gitattributes               # Git LFS rules (managed by Download)
├── Cargo.toml                   # Binaries: Download, SideCar, SideCarServe
└── README.md
```

---

## In the Land Project 🔌

`SideCar` vendored binaries are the source of truth for the `Node.js` runtime
`Cocoon` runs on, and `SideCarServe` is the launcher for the node-served
workbench. During the application build, `Mountain`'s assembly consumes the
`node-runtime` provider; at run time `Cocoon` receives a deterministic path - no
runtime detection, no fallback chains, no platform-specific edge cases.
`Rest server` compiles the tree `SideCarServe` runs; `Water`'s `Node` provisions
the patched `Node.js` a live harness needs.

### Integration 🔗

| Consumer          | Language                   | How `SideCar` Delivers                                   | Integration Point                                                                  |
| ----------------- | -------------------------- | -------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| **`Cocoon`** 🦋    | `TypeScript`, `JavaScript` | Platform-matched `Node.js` binary at a known path        | `Mountain` spawns the vendored binary; `Cocoon` runs on it                         |
| **`Mountain`** ⛰️ | `Rust` / `Tauri`           | `node-runtime` provider and a deterministic runtime path | Assembly consumes the provider; the launcher or spawner picks the triple           |
| **`Rest`** ⛱️     | `Rust`                     | Launches the `serve.js` tree `Rest server` produced      | `SideCarServe --tree <dir> --port <port>`                                          |
| **`Water`** 💧     | `Rust`                     | Vendored distributions alongside the patched Node flow   | `Node` returns `<Prefix>/bin/node`; `SideCar` holds the unpatched set              |
| **`Mist`** 🌫️     | `Rust`                     | DNS override resource for isolated resolution            | `Resource/dns-override.js` reads `Resolve` and targets the embedded Hickory server |

The `Download` `Rust` binary populates the `SideCar` layout once during project
setup by fetching official distributions from `nodejs.org` and organizing them
by target triple and major version. Subsequent runs only fetch new or updated
versions.

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.95.0 or later (edition 2024)
- `Git LFS` installed and configured (for binary tracking)
- Network access to `nodejs.org` for vendoring

### Build 📦

```bash
cd Element/SideCar
cargo build --release
```

This produces three binaries under `Target/release/`: `Download`, `SideCar` and
`SideCarServe`.

### Run the Vendoring Pipeline 🚀

```bash
# Vendor every platform and major version (Download and SideCar run the same pipeline)
./Target/release/Download

# Or through the Element's default binary
./Target/release/SideCar
```

`Download` resolves each major against the `nodejs.org` version index, skips
`<triple>/NODE/<major>` entries already at the resolved latest patch, downloads
the rest concurrently into `Temporary/`, extracts them into
`<triple>/NODE/<major>/`, updates `Cache.json`, and cleans the temporary
archives.

### Launch a Server Tree 🚀

```bash
# Run Rest's server tree with the vendored Node.js
./Target/release/SideCarServe --tree ../Rest/Target/Microsoft/VSCode --port 8145

# Explicit Node binary, or via the Node / LandTree / Port environment variables
./Target/release/SideCarServe --node /path/to/node --tree ./tree --port 8145
```

`SideCarServe` resolves the `Node.js` binary in this order: `--node`, the `Node`
environment variable, the vendored `NODE/<version>/bin/node` for the current
target triple (highest major first), then `node` on `PATH`. It refuses a tree
without `serve.js` with exit status 2 and a missing binary with exit status 1.

### Test 🧪

```bash
# Assembly contract test
cargo test -p SideCar

# Download pipeline unit tests (platform matrix, cache, .gitattributes)
cargo test -p SideCar --bin Download
```

### Key Dependencies 🧩

| Crate                               | Purpose                                                    |
| ----------------------------------- | ---------------------------------------------------------- |
| `tokio`                             | Async runtime and concurrent downloads                     |
| `reqwest`                           | HTTPS client for the version index and archives            |
| `zip`, `tar`, `flate2`              | Archive extraction (`zip` for Windows, `tar.gz` elsewhere) |
| `serde`, `serde_json`, `toml`       | Cache and manifest serialization                           |
| `futures`                           | Concurrent task driving                                    |
| `tempfile`                          | Temporary staging directories                              |
| `num_cpus`                          | Concurrency sizing                                         |
| `colored`, `log`, `env_logger`      | Console reporting and `RUST_LOG` filtering                 |
| `anyhow`                            | Error reporting                                            |
| `tauri`, `bbtree`                   | Workspace runtime and store substrates                     |
| `Connective`, `Composite`, `Lexeme` | Assembly, build directives and lexemes                     |
| `Common`                            | Shared telemetry and workspace types                       |

---

## Security 🔒

`SideCar` enforces binary integrity at multiple layers:

| Layer                     | Mechanism                                                                                                                                                   |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Source of Truth**       | Binaries are fetched exclusively from `nodejs.org` official distribution feeds (`nodejs.org/dist/`) - no third-party mirrors                                |
| **Checksum Verification** | **Not performed today.** Download and extraction failures propagate as `anyhow` errors; checksum verification is a documented gap, not an implied guarantee |
| **Deterministic Layout**  | Path `<triple>/NODE/<major>/` is the identity of a runtime - a consumer looks up a path rather than substituting at runtime                                 |
| **`Git LFS` Integrity**   | Large binaries tracked through `Git LFS` with auto-managed `.gitattributes` pointer rules                                                                   |
| **Launcher Refusal**      | `SideCarServe` refuses a tree without `serve.js` and a missing `Node.js` binary by name and exit status                                                     |
| **DNS Scope**             | `Resource/dns-override.js` redirects resolution only to the server named by `Resolve` (default `127.0.0.1:5380`)                                            |

---

## Compatibility 🔌

`SideCar` is designed to integrate with:

| Target            | Integration                                                                        |
| ----------------- | ---------------------------------------------------------------------------------- |
| **`Cocoon`** 🦋    | Provides the exact `Node.js` binary at a deterministic path - no runtime detection |
| **`Mountain`** ⛰️ | `node-runtime` provider; binary selected by target triple                          |
| **`Rest`** ⛱️     | `SideCarServe` launches the `serve.js` tree `Rest server` produced                 |
| **`Water`** 💧     | Complements `Node`'s patched Node provisioning                                     |
| **`nodejs.org`**  | Official distribution source; version resolution via the version index             |
| **`Git LFS`**     | Large binary tracking via auto-managed `.gitattributes`                            |
| **`Node.js`**     | Majors 16-24 across five target triples                                            |

---

## API Reference 📖

- **[`Rust` API Documentation](https://rust.documentation.sidecar.editor.land/)**
- [Architecture](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/Architecture.md) -
  detailed architecture document
- [DeepDive](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/DeepDive.md) -
  technical deep-dive

---

## Related Documentation 📖

- [Architecture Overview](https://Editor.Land/Doc/architecture) - `Land` system
  architecture
- [Why Rust](https://Editor.Land/Doc/why-rust) - Why `Rust` for the vendoring
  tooling
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/SideCar/tree/Current/CHANGELOG.md) -
  version history
- **Mountain** ⛰️ - native desktop shell -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Cocoon** 🦋 - `Node.js` extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Rest** ⛱️ - compiler and server build pipeline -
  [GitHub](https://github.com/CodeEditorLand/Rest)
- **Water** 💧 - Splash repository and probe -
  [GitHub](https://github.com/CodeEditorLand/Water)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/SideCar/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/SideCar/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/SideCar) |
[Report an Issue](https://github.com/CodeEditorLand/SideCar/issues) |
[Security Policy](https://github.com/CodeEditorLand/SideCar/security/policy)
