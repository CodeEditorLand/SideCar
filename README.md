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

# [**SideCar**][SideCar] 🚃

**Plane / Owner** - Product plane, owner [`SideCar`][SideCar] 🚃: the vendored
`Node.js` runtime manager for [`Land`][Land] 🏞️. It ships official `Node.js`
distributions per target triple and major version, keeps `Cache.json` and
`.gitattributes` current, and launches the [`Rest`][Rest] ⛱️ server tree with
the resolved runtime. Its product-plane boundary gate
(`Configuration/Source/Boundary.rs`, `Test/Boundary.rs`) scans the tree for
`Research/` and driver-artifact references, forbidden dependencies, local
ledgers, and facades.

Prebuilt `Node.js` Sidecar for [`Land`][Land] 🏞️

> **`VS Code` ships one `Node.js` binary and detects the platform at runtime,
> with fallback chains that fail in edge cases - `Alpine Linux`, custom `glibc`
> versions, `ARM` configurations. [`SideCar`][SideCar] 🚃 vendors the exact
> `Node.js` distribution for each target triple and major version ahead of time,
> so [`Cocoon`][Cocoon] 🦋 always gets the binary that matches the host. No
> runtime detection, no fallback chains, no surprises.**

_"The right binary, for the right platform, at the right time."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/SideCar/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![Node.js](https://img.shields.io/badge/Node.js-16--24-339933.svg)](https://nodejs.org/)

**[`Rust` API Documentation](https://rust.documentation.sidecar.editor.land/)**
📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Boundaries](#boundaries)
9. [Getting Started](#getting-started)
10. [Security](#security)
11. [Compatibility](#compatibility)
12. [API Reference](#api-reference)
13. [Related Documentation](#related-documentation)
14. [License](#license)
15. [Changelog](#changelog)
16. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**`SideCar`**][SideCar] 🚃 is the vendored `Node.js` runtime manager for the
[**`Land`**][Land] 🏞️ Code Editor. It vendors full `Node.js` distributions under
a deterministic layout - `<target-triple>/NODE/<major>/` - so
[**`Cocoon`**][Cocoon] 🦋, [`Land`][Land] 🏞️'s `Node.js` extension host,
receives the exact runtime binary that matches the target platform and major
version. [`SideCar`][SideCar] 🚃 resolves the runtime through a single lookup at
build or launch time instead of runtime detection and fallback chains.

[`SideCar`][SideCar] 🚃 makes the editor's extension host and server workbench
start reliably on every supported platform. Users do not need a matching
`Node.js` installed. [`Cocoon`][Cocoon] 🦋 always finds the binary built for the
host, and `SideCarServe` starts the served workbench with that same runtime.

`VS Code` ships one `Node.js` binary and detects the platform at runtime - a
strategy that breaks on `Alpine Linux`, custom `glibc` versions, and `ARM`
configurations. [`SideCar`][SideCar] 🚃 avoids this class of failure by
vendoring the official distribution per target triple and major version, and by
owning the launcher that starts a [`Rest`][Rest] ⛱️-built server tree with the
vendored runtime.

[`SideCar`][SideCar] 🚃 is a separate Element from the sidecar processes
[`Mountain`][Mountain] ⛰️ orchestrates ([`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁):
it supplies the `Node.js` runtime those processes run on and is not itself an
extension-host or daemon process.

The crate ships three binaries over one shared pipeline:

- **`Download`** - the vendoring tool: resolves the latest patch for each
  requested major, downloads the official archives concurrently, verifies each
  archive against `SHASUMS256.txt`, extracts them into the target-triple layout,
  and updates `Cache.json` and `.gitattributes`.
- [**`SideCar`**][SideCar] 🚃 - the Element's default binary: runs the same
  vendoring pipeline as `Download` through `LibrarySideCar::Download::Fn`; a
  bare invocation runs the default `Vendor` verb.
- **`SideCarServe`** - the node-server launcher: resolves the `Node.js` binary
  (`--Node`, `Node` environment variable, the vendored
  `NODE/<version>/bin/node`, or `node` on `PATH`) and runs `serve.js` from a
  tree with `--port <Port> --without-connection-token`.

**[`SideCar`][SideCar] 🚃 is engineered to:**

1. **Provide Portable Runtimes** - Ship vendored `Node.js` distributions that
   eliminate user dependency requirements and system-`Node.js` coupling.
2. **Enable Deterministic Layout** - Organize binaries by target triple and
   major version (`<triple>/NODE/<major>/`) for build-time and launch-time
   selection with no runtime detection.
3. **Support Multiple Platforms** - Cover `macOS`, `Linux`, and `Windows` on
   `x86_64` and `aarch64` - five target triples across `Node.js` majors 16-24.
4. **Automate Vendoring** - Fetch, verify, resolve, cache and `Git LFS`-track
   the official distributions through one `Rust` pipeline.
5. **Launch the Served Workbench** - Start `Rest server`'s `serve.js` tree with
   the vendored `Node.js` through `SideCarServe`.

---

## Key Features 🚃

- **Deterministic Layout.**

    Every runtime lives at `<triple>/NODE/<major>/` (for example
    `aarch64-apple-darwin/NODE/24/`), as the full official distribution: `bin/`,
    `include/`, `lib/`, `share/`, `CHANGELOG.md`, `LICENSE` and `README.md`. A
    consumer looks up a path; it never guesses.

- **Platform Matrix.**

    Five target triples, each with its `nodejs.org` download identifier and
    archive format:

| Target triple               | Download identifier | Archive  |
| --------------------------- | ------------------- | -------- |
| `x86_64-pc-windows-msvc`    | `win-x64`           | `zip`    |
| `x86_64-unknown-linux-gnu`  | `linux-x64`         | `tar.gz` |
| `aarch64-unknown-linux-gnu` | `linux-arm64`       | `tar.gz` |
| `x86_64-apple-darwin`       | `darwin-x64`        | `tar.gz` |
| `aarch64-apple-darwin`      | `darwin-arm64`      | `tar.gz` |

- **Major Version Matrix.**

    `NODE` majors 16 through 24 are vendored (`GetSidecarsToFetch::Fn`). Each
    major resolves to the latest patch release from the `nodejs.org` version
    index (`ResolveLatestPatchVersion::Fn`), so a new patch is picked up on the
    next vendoring run without editing a pinned version.

- **`Cache.json`.**

    Maps `<triple>/NODE/<major>` (for example `x86_64-pc-windows-msvc/NODE/24`)
    to the full version last downloaded. A task whose resolved latest version
    equals the cached version is skipped only while its `<triple>/NODE/<major>/`
    directory exists; a missing install or a newer patch is scheduled. Load
    recovers from a missing, unreadable, or malformed file with an empty cache
    and a warning; save writes tab-indented JSON with entries sorted
    alphabetically by key. `Cache.json` is the checked-in external manifest
    consumed by Maintain (`Derive::Runtime::Extract`); load refuses an unknown
    top-level field, a missing or wrong-typed `Entries` and any key that is not
    three non-empty `/`-separated segments, save refuses such an entry, and save
    publishes atomically through `Hosted::File::WriteChangedBytes`.

- **Concurrent Downloads.**

    `Download` uses `Tokio` to fetch multiple runtime archives in parallel from
    `nodejs.org/dist/`, with at most `min(num_cpus, 8)` tasks in flight. One
    shared HTTP client carries a 30-second connect timeout and a 600-second
    total request timeout; a zero duration is refused before any download. The
    body is streamed to disk with an expected-length check, so a partial
    download is never mistaken for a complete file.

- **SHA-256 Verification.**

    After the body completes, `DownloadFile` fetches the sibling
    `SHASUMS256.txt` and compares the archive's SHA-256 digest (`SHA256File`,
    lower-case hex in 64 KiB chunks). A missing entry or a digest mismatch is an
    error and a mismatched file is removed; a host without `SHASUMS256.txt`
    skips verification with a warning.

- **Extraction and Install.**

    `ExtractArchive` fully extracts `zip` on Windows and `tar.gz` elsewhere;
    `ProcessDownloadTask` removes any existing destination and renames the
    extracted folder into `<triple>/NODE/<major>/`. A missing extracted folder
    is an error.

- **`Git LFS` Bookkeeping.**

    `UpdateGitattributes` creates `.gitattributes` or appends missing rules for
    `**/NODE/**/bin/node`, `node.exe`, `npm`, `npx`, `corepack` (and their
    Windows spellings) plus the `Target/` binaries. The vendored runtimes stay
    in LFS and the repository stays lean.

- **`SideCarServe` Launcher.**

    `SideCarServe` starts the node-served workbench. It takes
    `Serve --Tree <dir>` (or `LandTree`, or the current directory when it holds
    `serve.js`), `--Node <path>` (or the `Node` environment variable, or the
    vendored highest-sorting `NODE/<version>/bin/node` for the current triple on
    Unix, `NODE/<version>/node.exe` on Windows, or `node` on `PATH`), and
    `--Port <port>` (or `Port`, default `8145`). It runs
    `serve.js --port <port> --without-connection-token` in the tree and
    propagates the child's exit status. Flags accept lowercase aliases
    (`--tree`, `--node`, `--port`); verbs are PascalCase (`Vendor`, `Serve`) and
    a lowercase verb spelling is refused by the parser.

- **Build-Time Staging.**

    `Maintain Build` reads `NODE_VERSION`, detects the host target triple, and
    stages `<triple>/NODE/<version>/node.exe` (Windows) or
    `<triple>/NODE/<version>/bin/node` (Unix) as `node-<triple><EXE_SUFFIX>` in
    `Element/Mountain/Binary/` staging directory. A missing binary refuses the
    build.

- **Composite Assembly.**

    `Assembly` declares the Element's materials (`Download`, `Extract`,
    `SideCarProcess`), requires `clock` and `filesystem`, and provides
    `node-runtime` to the Land graph.

- **Refusal Over Guess.**

    Any failed, cancelled, or panicked download task yields one aggregate error
    naming the failing count and total; the process exits non-zero.
    `SideCarServe` refuses a tree without `serve.js`, an explicit `--Node` that
    is not a file, a missing `Node.js` source, and a child that cannot start,
    each with a named message and exit status `1`; a running child's exit status
    is propagated.

---

## Core Architecture Principles 🏗️

| Principle                   | Description                                                                                                                                                             | Key Components                                                  |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| **Deterministic Delivery**  | Path is identity: `<triple>/NODE/<major>/` names the exact runtime. No runtime detection, no fallback chains.                                                           | Target-triple directories, `Cache.json`                         |
| **Offline-First Vendoring** | `Download` populates the layout once; `Cache.json` skips majors already at the resolved latest patch.                                                                   | `Download::Fn`, `DownloadCache`, `ResolveLatestPatchVersion`    |
| **Platform Completeness**   | Cover every target triple [`Land`][Land] 🏞️ ships on - five triples across macOS, Linux and Windows on `x86_64` and `aarch64`.                                          | `GetPlatformMatrix`                                             |
| **Version Resolution**      | A major version resolves to the latest patch from the official index; nothing is hand-pinned.                                                                           | `FetchNodeVersions`, `ResolveLatestPatchVersion`                |
| **Integrity Verified**      | Every archive is checked against its advertised `Content-Length` and the sibling `SHASUMS256.txt`; a missing entry or mismatch fails the task and removes the file.     | `DownloadFile`, `VerifyChecksum`, `SHA256File`, `ParseChecksum` |
| **Launcher Owns Selection** | `SideCarServe` is the one place that resolves which `Node.js` runs a server tree, in a documented order.                                                                | `CLI::Serve::Run::Support` (`Node`, `Tree`, `Vendored`)         |
| **Refusal Over Guess**      | A missing tree, missing binary or failing child is reported by name and exit status; a host without `SHASUMS256.txt` skips verification with a warning, never silently. | `ResolveNode`, `ResolveTree`, `Download`                        |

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
        Shasums["nodejs.org/dist/<version>/SHASUMS256.txt<br/>SHA-256 digests"]:::external
    end

    subgraph VENDOR["Download / SideCar - vendoring pipeline"]
        Download["Download::Fn<br/>resolve / fetch / verify / extract"]:::sidecar
        Cache["Cache.json<br/><triple>/NODE/<major> → version"]:::storage
        LFS[".gitattributes<br/>Git LFS rules"]:::storage
        Temp["Temporary/<br/>archive staging"]:::storage
        Assembly["Assembly<br/>provides node-runtime"]:::sidecar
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
        ResolveNode["Node - --Node / Node / vendored / PATH"]:::launcher
        ResolveTree["Tree - --Tree / LandTree / cwd"]:::launcher
        Spawn["spawn serve.js --port --without-connection-token"]:::launcher
        ResolveNode --> Spawn
        ResolveTree --> Spawn
    end

    subgraph CONSUMERS["Consumers"]
        RestTree["Rest server tree<br/>serve.js + out/"]:::consumer
        Cocoon["Cocoon - extension host"]:::consumer
        Maintain["Maintain Build<br/>NODE_VERSION staging"]:::consumer
        Mountain["Mountain - bundled Node<br/>spawns Cocoon"]:::consumer
    end

    NodeIndex --> Download
    NodeDist --> Download
    Shasums --> Download
    Download --> LAYOUT
    LAYOUT --> ResolveNode
    LAYOUT --> Maintain
    RestTree --> ResolveTree
    Spawn --> RestTree
    Assembly --> Maintain
    Maintain --> Mountain
    LAYOUT --> Mountain
    Mountain --> Cocoon
```

**Connection paths:**

| Path                                                                  | Protocol / Mechanism         | Use Case                                                                                             |
| --------------------------------------------------------------------- | ---------------------------- | ---------------------------------------------------------------------------------------------------- |
| `nodejs.org/dist/index.json` → `Download` 🚃                          | HTTPS (`reqwest`)            | Version index fetch (`FetchNodeVersions`)                                                            |
| `nodejs.org/dist/<version>/<archive>` → `Download` 🚃                 | HTTPS (`reqwest`)            | Archive download streamed to `Temporary/`                                                            |
| `nodejs.org/dist/<version>/SHASUMS256.txt` → `Download` 🚃            | HTTPS (`reqwest`)            | SHA-256 verification (`VerifyChecksum`)                                                              |
| `Download` 🚃 → layout directories                                    | Archive extraction           | `zip` / `tar.gz` extracted and installed to `<triple>/NODE/<major>/`                                 |
| `Download` 🚃 → `Cache.json`                                          | `serde_json`                 | Resolved version per `<triple>/NODE/<major>`                                                         |
| `Download` 🚃 → `.gitattributes`                                      | File write                   | Appends missing Git LFS rules for binaries                                                           |
| layout → `SideCarServe` 🚃                                            | File-system read             | Picks the vendored highest-sorting `NODE/<version>/bin/node` for the current triple                  |
| `SideCarServe` 🚃 → `serve.js`                                        | Process spawn                | Runs the [`Rest`][Rest] ⛱️ server tree with `--port` and no connection token; propagates exit status |
| layout → `Maintain Build` 🚃                                          | File copy                    | Stages the host binary selected by `NODE_VERSION` into `Element/Mountain/Binary/` staging directory  |
| `Assembly` 🚃 → [`Maintain`][Maintain] 💪🏻 / [`Mountain`][Mountain] ⛰️ | Composite `node-runtime` key | Provides the runtime to the Land assembly graph                                                      |

---

## Key Components 🧩

| Component                            | Path                                                                                             | Description                                                                                                                                                                                           |
| ------------------------------------ | ------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Vendoring Pipeline                   | `Configuration/Source/Download.rs`                                                               | `Download::Fn`: telemetry, logger, layout, cache, index, task generation, concurrent download/extract/install, cache save.                                                                            |
| Layout and Platform Matrix           | `Configuration/Source/Download/Support/Layout/`                                                  | `GetPlatformMatrix` (five triples), `GetSidecarsToFetch` (majors 24 down to 16), `GetBaseSidecarDirectory` / `FindBaseSidecarDirectory` (crate root from the executable), `UpdateGitattributes`.      |
| Network and Integrity                | `Configuration/Source/Download/Support/Network/`                                                 | `FetchNodeVersions` (`nodejs.org/dist/index.json`), `ResolveLatestPatchVersion`, `DownloadFile` (stream, `Content-Length` check), `VerifyChecksum` (`SHASUMS256.txt`), `SHA256File`, `ParseChecksum`. |
| Tasks and Cache                      | `Configuration/Source/Download/Support/Tasks/`                                                   | `DownloadTask`, `ProcessDownloadTask` (download, verify, extract, install, cache), `ExtractArchive`, `DownloadCache` (`Load`, `Save`), `ArchiveType`.                                                 |
| Timeouts and Logging                 | `Configuration/Source/Download/{RequestTimeout,ConnectTimeout,Logger,LogEnvironmentVariable}.rs` | `600 s` total request timeout, `30 s` connect timeout, and a `RUST_LOG`-driven coloured logger (default `info`).                                                                                      |
| `Download` Binary Entry              | `Configuration/Source/Bin/Download.rs`                                                           | Parses `CLI::Download::Root` and dispatches through `CLI::Download::Run`.                                                                                                                             |
| [`SideCar`][SideCar] 🚃 Binary Entry | `Configuration/Source/Main.rs`                                                                   | Parses the [`SideCar`][SideCar] CLI and dispatches through `CLI::Run`.                                                                                                                                |
| `SideCarServe` Binary Entry          | `Configuration/Source/Serve.rs`                                                                  | Parses `CLI::Serve::Root` and dispatches through `CLI::Serve::Run`.                                                                                                                                   |
| CLI Parsers and Dispatch             | `Configuration/Source/CLI.rs` and `Configuration/Source/CLI/`                                    | `Root`, `Verb`, `Run`, `Version`, the `Download` parser tree, and the `Serve` parser tree with `Run/Support/` helpers.                                                                                |
| Server Launcher                      | `Configuration/Source/CLI/Serve/Run.rs`                                                          | Resolves tree and Node, runs `serve.js --port <Port> --without-connection-token`, propagates exit status.                                                                                             |
| Library                              | `Configuration/Source/Library.rs`                                                                | Declares the crate's modules (`Assembly`, `Boundary`, `CLI`, `Download`); no `main`.                                                                                                                  |
| Assembly                             | `Configuration/Source/Assembly.rs`                                                               | `Composite::Material::Assembly::Struct`: materials `Download`, `Extract`, `SideCarProcess`; requires `clock`, `filesystem`; provides `node-runtime`.                                                  |
| Boundary                             | `Configuration/Source/Boundary.rs` and `Configuration/Source/Boundary/`                          | Product-plane boundary gate; delegates to `Common::Boundary`.                                                                                                                                         |
| Local Template                       | `Configuration/Source/Template.rs`                                                               | Local `S!` lexeme for the crate's TOML manifest reads.                                                                                                                                                |
| Build Script                         | `Configuration/Build.rs`                                                                         | Emits the package version and build identity.                                                                                                                                                         |
| Index Card Template                  | `Source/Template.rs`                                                                             | Element index card collected by `Maintain Template`.                                                                                                                                                  |
| Cache                                | `Cache.json`                                                                                     | Download cache: `<triple>/NODE/<major>` → full version (majors 16-24).                                                                                                                                |
| Git Attributes                       | `.gitattributes`                                                                                 | `Git LFS` pointer rules for vendored binaries and `Target/` outputs; managed by `Download`.                                                                                                           |
| Tests                                | `Test/Assembly.rs`, `Test/Boundary.rs`, `Test/Runtime.rs`                                        | Assembly contract, boundary gate, and CLI/version/serve entry gates (leaves under `Test/Runtime/`).                                                                                                   |

---

## Project Structure 🗺️

```text
Element/SideCar/
├── Configuration/
│   ├── Build.rs                 # Emits package version and build identity
│   └── Source/
│       ├── Library.rs           # Crate root (Assembly, Boundary, CLI, Download)
│       ├── Main.rs              # `SideCar` binary entry (CLI::Root -> CLI::Run)
│       ├── Bin/
│       │   └── Download.rs      # `Download` binary entry (CLI::Download::Root -> CLI::Download::Run)
│       ├── Serve.rs             # `SideCarServe` binary entry (CLI::Serve::Root -> CLI::Serve::Run)
│       ├── CLI.rs               # Parser trees and dispatch declarations
│       ├── CLI/
│       │   ├── Root.rs          # `SideCar` clap root
│       │   ├── Verb.rs          # `Vendor` verb
│       │   ├── Run.rs           # Dispatches bare/Vendor to Download::Fn
│       │   ├── Version.rs       # Build identity
│       │   ├── Download/        # `Download` parser tree (Root, Verb, Run)
│       │   └── Serve/           # `SideCarServe` parser tree; Run/Support/ helpers
│       ├── Download.rs          # Vendoring pipeline entry (Download::Fn)
│       ├── Download/
│       │   ├── Support/
│       │   │   ├── Layout/      # Base dir, platform matrix, majors, .gitattributes
│       │   │   ├── Network/     # Index, archive download, SHASUMS256.txt verification
│       │   │   └── Tasks/       # Download task, extraction, cache, install
│       │   ├── GitAttributes    # `.gitattributes` header included by UpdateGitattributes
│       │   ├── RequestTimeout.rs
│       │   ├── ConnectTimeout.rs
│       │   ├── Logger.rs
│       │   ├── LogEnvironmentVariable.rs
│       │   ├── Tests.rs         # Unit tests + Tests/ leaves
│       │   └── ...
│       ├── Assembly.rs          # Composite assembly (node-runtime)
│       ├── Boundary.rs          # Product-plane boundary gate (+ Boundary/)
│       └── Template.rs          # Local S! lexemes
├── aarch64-apple-darwin/
│   └── NODE/                    # Populated by a vendor run; placeholders tracked
├── aarch64-unknown-linux-gnu/
│   └── NODE/
├── x86_64-apple-darwin/
│   └── NODE/
├── x86_64-pc-windows-msvc/
│   └── NODE/
├── x86_64-unknown-linux-gnu/
│   └── NODE/
├── Temporary/                   # Per-task download staging (cleaned by tempdir)
├── Target/                      # Cargo build output (gitignored)
├── Test/
│   ├── Assembly.rs              # Assembly contract test
│   ├── Boundary.rs              # Product-plane boundary gate tests
│   └── Runtime.rs               # CLI, version, and serve entry gates (+ Runtime/)
├── Documentation/
│   ├── GitHub/                  # README.md, Architecture.md, DeepDive.md
│   └── Rust/                    # Cargo doc output
├── Source/
│   └── Template.rs              # Element index card collected by Maintain Template
├── Cache.json                   # Resolved version per <triple>/NODE/<major>
├── .gitattributes               # Git LFS rules (managed by Download)
├── Cargo.toml                   # Library + Download, SideCar, SideCarServe binaries
└── README.md
```

---

## In the Land Project 🔌

[`SideCar`][SideCar] 🚃 vendored binaries are the source of truth for the
`Node.js` runtime [`Cocoon`][Cocoon] 🦋 runs on, and `SideCarServe` is the
launcher for the node-served workbench. [`SideCar`][SideCar] 🚃 is a separate
Element from the sidecar processes [`Mountain`][Mountain] ⛰️ orchestrates
([`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁): it supplies the `Node.js` runtime
those processes run on and is not itself an extension-host or daemon process.

At build time, `Maintain Build` reads `NODE_VERSION` (from `--NodeVersion` or
the `NODE_VERSION` environment variable), detects the host target triple, and
copies the host binary from this Element's `<triple>/NODE/<version>/` tree into
`Element/Mountain/Binary/` staging directory as `node-<triple><EXE_SUFFIX>`. A
missing source refuses the build with a message naming the missing
`<triple>/NODE/<version>` path. [`Mountain`][Mountain] ⛰️'s assembly consumes
the `node-runtime` provider; at run time [`Cocoon`][Cocoon] 🦋 receives a
deterministic path - no runtime detection, no fallback chains, no
platform-specific edge cases. `Rest server` compiles the tree `SideCarServe`
runs; [`Water`][Water] 💧 provisions the patched `Node.js` a live harness needs.
[`SideCar`][SideCar] 🚃 does not depend on [`Mist`][Mist] 🌫️.

### Integration 🔗

| Consumer                      | Language                   | How [`SideCar`][SideCar] 🚃 Delivers                        | Integration Point                                                                                                                                          |
| ----------------------------- | -------------------------- | ----------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**`Cocoon`**][Cocoon] 🦋     | `TypeScript`, `JavaScript` | Platform-matched `Node.js` binary at a known path           | [`Mountain`][Mountain] ⛰️ spawns the vendored binary; [`Cocoon`][Cocoon] runs on it                                                                        |
| [**`Mountain`**][Mountain] ⛰️ | `Rust` / `Tauri`           | `node-runtime` provider and a staged `Node.js` binary       | `Maintain Build` stages `node-<triple><EXE_SUFFIX>` into `Element/Mountain/Binary/`; assembly consumes the provider                                        |
| [**`Maintain`**][Maintain] 💪🏻 | `Rust`                     | Vendored layout selected by `NODE_VERSION`                  | `Maintain Build` reads `NODE_VERSION`, detects the host triple, and stages the host binary; a missing binary refuses the build                             |
| [**`Rest`**][Rest] ⛱️         | `Rust`                     | Launches the `serve.js` tree `Rest server` produced         | `SideCarServe --Tree <dir> --Port <port>`                                                                                                                  |
| [**`Water`**][Water] 💧       | `Rust`                     | Vendored distributions alongside the patched `Node.js` flow | [`Water`][Water] provisions a patched `Node.js` for a live harness; [`SideCar`][SideCar] 🚃 holds the unpatched vendored set; complementary, not dependent |
| [**`Mist`**][Mist] 🌫️         | `Rust`                     | None                                                        | Separate Element for DNS isolation and local WebSocket transport; [`SideCar`][SideCar] 🚃 does not depend on it                                            |

The `Download` `Rust` binary populates the [`SideCar`][SideCar] 🚃 layout on
demand by fetching official distributions from `nodejs.org` and organizing them
by target triple and major version. Subsequent runs skip entries already at the
resolved latest patch and fetch only new or updated versions.

---

## Boundaries 🚧

- **Not a sidecar process.** [`SideCar`][SideCar] 🚃 is not
  [`Cocoon`][Cocoon] 🦋 or [`Air`][Air] 🪁; it supplies the `Node.js` runtime
  those processes run on and does not orchestrate them.
- **Not a runtime service.** `Download` and [`SideCar`][SideCar] 🚃 vendor;
  `SideCarServe` launches `serve.js` and exits with the child's status.
  [`SideCar`][SideCar] 🚃 has no long-running process of its own.
- **Fixed matrices.** Only `NODE` and the five triples in
  `GetPlatformMatrix::Fn` are vendored; `GetSidecarsToFetch::Fn` lists majors
  `16` through `24`. Adding a runtime, platform, or major is a code edit.
- **Filesystem writes.** The vendoring pipeline writes `Cache.json`,
  `.gitattributes`, `Temporary/`, and `<triple>/NODE/<major>/`. It makes no
  other filesystem writes.
- **No DNS.** [`Mist`][Mist] 🌫️ is a separate Element; [`SideCar`][SideCar] 🚃
  does not depend on [`Mist`][Mist] 🌫️ and does not configure DNS.
- **Build-time staging.** `Maintain Build` reads `NODE_VERSION`, detects the
  host target triple, and copies the host binary from this Element's
  `<triple>/NODE/<version>/` tree into `Element/Mountain/Binary/` staging
  directory. A missing binary refuses the build.
- **Checksum availability.** Downloads are verified against the sibling
  `SHASUMS256.txt` when the host publishes it. A missing entry or a digest
  mismatch is an error and a mismatched file is removed; a host without the file
  skips verification with a warning.
- **Telemetry.** `Download::Fn` initializes telemetry once with `Tier::SideCar`.
  Telemetry is OTLP-only and dev-opt-in; capture is a no-op in release builds or
  when capture is off.
- **No generated trees.** [`SideCar`][SideCar] 🚃 has no generated source tree.
  `Target/` is Cargo build output and `Documentation/Rust/doc` is generated
  Cargo documentation.

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.85.0 or later (the workspace `rust-version`; edition 2024; the
  workspace pins a nightly toolchain with `rust-toolchain.toml`)
- `Git LFS` installed and configured (for binary tracking)
- Network access to `nodejs.org` for vendoring

### Build 📦

```bash
cd Element/SideCar
cargo build --release
```

This produces three binaries under `Target/release/`: `Download`,
[`SideCar`][SideCar] 🚃 and `SideCarServe` (`.exe` on Windows).

### Run the Vendoring Pipeline 🚀

```bash
# Vendor every platform and major version (bare invocation runs Vendor)
./Target/release/Download

# The explicit PascalCase verb, or the Element's default binary
./Target/release/Download Vendor
./Target/release/SideCar Vendor
```

`Download` resolves each major against the `nodejs.org` version index, skips
`<triple>/NODE/<major>` entries already at the resolved latest patch, downloads
the rest concurrently into `Temporary/`, verifies each archive against
`SHASUMS256.txt`, extracts them into `<triple>/NODE/<major>/`, updates
`Cache.json`, and cleans the temporary archives. Verbs are PascalCase (`Vendor`,
`Serve`); a lowercase verb spelling is refused by the parser. All three binaries
print their build identity with `--version` (`LAND_BUILD_IDENTITY` when the
build script emitted it, otherwise `CARGO_PKG_VERSION`).

### Launch a Server Tree 🚀

```bash
# Run Rest's server tree with the vendored Node.js
./Target/release/SideCarServe --Tree ../Rest/Target/Microsoft/VSCode --Port 8145

# Explicit Node binary, or via the Node / LandTree / Port environment variables
./Target/release/SideCarServe --Node /path/to/node --Tree ./tree --Port 8145
```

`SideCarServe` defaults to the `Serve` verb when invoked bare. It resolves the
`Node.js` binary in this order: `--Node` (must be a file), the `Node`
environment variable (when it names a file), the vendored
`NODE/<version>/bin/node` on Unix or `NODE/<version>/node.exe` on Windows for
the current target triple (highest-sorting version directory holding the
binary), then `node` on `PATH`. On Windows, `PATH` probing honors every
`PATHEXT` entry in order and falls back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT`
is unset or empty. The tree resolves from `--Tree`, `LandTree`, or the current
directory when it holds `serve.js`; the port resolves from `--Port`, `Port`, or
`8145`. Flags accept lowercase aliases (`--tree`, `--node`, `--port`). A tree
without `serve.js` is refused with a message saying to run `Rest Server` first;
an explicit `--Node` that is not a file, a missing Node source, and a child that
cannot start are each reported by name and exit status `1`. A running child's
exit status is propagated.

### Test 🧪

```bash
# Library unit tests: download pipeline and launcher helpers
cargo test -p SideCar --lib

# Assembly contract test
cargo test -p SideCar --test Assembly

# Product-plane boundary gate
cargo test -p SideCar --test Boundary

# CLI, version, and serve entry gates
cargo test -p SideCar --test Runtime
```

The `Runtime` launch gate uses a POSIX shell fixture as the fake Node child, so
it runs on Unix only; the refusal tests run everywhere.

### Key Dependencies 🧩

| Crate                                            | Purpose                                                            |
| ------------------------------------------------ | ------------------------------------------------------------------ |
| `tokio`                                          | Async runtime and concurrent downloads                             |
| `reqwest`                                        | HTTPS client for the version index, archives, and `SHASUMS256.txt` |
| `sha2`                                           | SHA-256 digest of downloaded archives                              |
| `zip`, `tar`, `flate2`                           | Archive extraction (`zip` for Windows, `tar.gz` elsewhere)         |
| `serde`, `serde_json`, `toml`                    | Cache, manifest, and version-index serialization                   |
| `futures`                                        | Concurrent task driving                                            |
| `tempfile`                                       | Per-task temporary staging directories                             |
| `num_cpus`                                       | Concurrency sizing (`min(num_cpus, 8)`)                            |
| `clap`                                           | PascalCase CLI parsers and verbs                                   |
| `colored`, `log`, `env_logger`                   | Console reporting and `RUST_LOG` filtering                         |
| `anyhow`                                         | Error reporting                                                    |
| `bbtree`                                         | Sorted cache-entry map                                             |
| [`Common`][Common] 🧑🏻‍🏭                            | Shared telemetry and workspace types                               |
| `Composite`, `Compositional`, `Hosted`, `Lexeme` | Assembly, build directives, CLI entry, and lexemes                 |

---

## Security 🔒

[`SideCar`][SideCar] 🚃 enforces binary integrity at multiple layers:

| Layer                    | Mechanism                                                                                                                                                                                                          |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Source of Truth**      | Binaries are fetched exclusively from `nodejs.org` official distribution feeds (`nodejs.org/dist/`) - no third-party mirrors                                                                                       |
| **SHA-256 Verification** | Each archive is checked against the sibling `SHASUMS256.txt`: a missing entry or digest mismatch is an error and the mismatched file is removed; a host without `SHASUMS256.txt` skips verification with a warning |
| **Transfer Integrity**   | Streams are checked against their advertised `Content-Length`; a short stream is discarded as a partial download                                                                                                   |
| **Bounded Requests**     | The shared HTTP client uses a `30 s` connect timeout and a `600 s` total request timeout; a zero duration is refused before any download                                                                           |
| **Deterministic Layout** | Path `<triple>/NODE/<major>/` is the identity of a runtime - a consumer looks up a path rather than substituting at runtime                                                                                        |
| **`Git LFS` Integrity**  | Large binaries tracked through `Git LFS` with auto-managed `.gitattributes` pointer rules                                                                                                                          |
| **Launcher Refusal**     | `SideCarServe` refuses a tree without `serve.js`, an explicit `--Node` that is not a file, a missing Node source, and a child that cannot start, each with a named message and exit status `1`                     |

See
[`SECURITY.md`](https://github.com/CodeEditorLand/SideCar/tree/Current/SECURITY.md)
for the security policy.

---

## Compatibility 🔌

[`SideCar`][SideCar] 🚃 is designed to integrate with:

| Target                        | Integration                                                                                                 |
| ----------------------------- | ----------------------------------------------------------------------------------------------------------- |
| [**`Cocoon`**][Cocoon] 🦋     | Provides the exact `Node.js` binary at a deterministic path - no runtime detection                          |
| [**`Mountain`**][Mountain] ⛰️ | `node-runtime` provider and build-time staging of the host binary                                           |
| [**`Maintain`**][Maintain] 💪🏻 | Reads `NODE_VERSION` and stages the host binary; a missing binary refuses the build                         |
| [**`Rest`**][Rest] ⛱️         | `SideCarServe` launches the `serve.js` tree `Rest server` produced                                          |
| [**`Water`**][Water] 💧       | Provisions a patched `Node.js` for a live harness; [`SideCar`][SideCar] 🚃 holds the unpatched vendored set |
| [**`Mist`**][Mist] 🌫️         | Separate Element; DNS isolation and local WebSocket transport; not a dependency                             |
| **`nodejs.org`**              | Official distribution source; version resolution via the version index and `SHASUMS256.txt`                 |
| **`Git LFS`**                 | Large binary tracking via auto-managed `.gitattributes`                                                     |
| **`Node.js`**                 | Majors 16-24 across five target triples                                                                     |

---

## API Reference 📖

- **[`Rust` API Documentation](https://rust.documentation.sidecar.editor.land/)**
- [Documentation Index](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/README.md) -
  architecture summary, source map, and boundaries
- [Architecture](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/Architecture.md) -
  module map, binary resolution, download system, platforms, cache, and launcher
- [DeepDive](https://github.com/CodeEditorLand/SideCar/tree/Current/Documentation/GitHub/DeepDive.md) -
  data flow, CLI surface, integration points, configuration, and limits

---

## Related Documentation 📖

- [Architecture Overview](https://Editor.Land/Doc/architecture) -
  [`Land`][Land] 🏞️ system architecture
- [Why Rust](https://Editor.Land/Doc/why-rust) - Why `Rust` for the vendoring
  tooling
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  build pipeline integration
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components
- [CHANGELOG](https://github.com/CodeEditorLand/SideCar/tree/Current/CHANGELOG.md) -
  version history
- [**Mountain**][Mountain] ⛰️ - native desktop shell -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Cocoon**][Cocoon] 🦋 - `Node.js` extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Rest**][Rest] ⛱️ - compiler and server build pipeline -
  [GitHub](https://github.com/CodeEditorLand/Rest)
- [**Water**][Water] 💧 - Splash repository and probe -
  [GitHub](https://github.com/CodeEditorLand/Water)
- [**Mist**][Mist] 🌫️ - DNS isolation and local WebSocket transport (separate
  Element; not a dependency) - [GitHub](https://github.com/CodeEditorLand/Mist)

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

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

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

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/SideCar) |
[Report an Issue](https://github.com/CodeEditorLand/SideCar/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
