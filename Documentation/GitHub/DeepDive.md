# [`SideCar`][SideCar] 🚃 - Deep Dive

[`SideCar`][SideCar] 🚃 provides the binary distribution layer within the Land
ecosystem. [**SideCar**][SideCar] 🚃 vendors the official `Node.js`
distributions for each target triple and major version, keeps the download cache
and Git LFS rules, and launches [`Rest`][Rest] ⛱️'s server tree with the
resolved runtime. [`SideCar`][SideCar] 🚃 is a separate Element from the sidecar
processes [`Mountain`][Mountain] ⛰️ orchestrates ([`Cocoon`][Cocoon] 🦋,
[`Air`][Air] 🪁): [`SideCar`][SideCar] 🚃 supplies the `Node.js` runtime those
processes run on.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Data Flow](#data-flow)
4. [CLI Surface](#cli-surface)
5. [Integration Points](#integration-points)
6. [Configuration](#configuration)
7. [Limits](#limits)

---

## Architecture 🏗️

[`SideCar`][SideCar] 🚃 is a Rust library with three binary entry points over
one shared pipeline. `Download` and [`SideCar`][SideCar] 🚃 run the same
vendoring pipeline; `SideCarServe` resolves a `Node.js` binary and a tree
holding `serve.js` and spawns the server. The library declares `Assembly`,
`Boundary`, `CLI`, and `Download`.

```mermaid
graph TB
    subgraph "SideCar - Runtime Vendoring and Launch"
        Library["Configuration/Source/Library.rs\nAssembly, Boundary, CLI, Download"]
        CLI["Configuration/Source/CLI.rs\nSideCar / Download / SideCarServe parsers"]
        Download["Configuration/Source/Download.rs\nvendoring pipeline"]
        Layout["Configuration/Source/Download/Support/Layout\nbase dir, platform matrix, majors, .gitattributes"]
        Network["Configuration/Source/Download/Support/Network\nindex.json, SHASUMS256.txt, archive"]
        Tasks["Configuration/Source/Download/Support/Tasks\ndownload task, extract, cache, install"]
        Serve["Configuration/Source/CLI/Serve/Run.rs\nSideCarServe launcher"]
        Assembly["Configuration/Source/Assembly.rs\nmaterials + node-runtime provider"]
    end

    subgraph "External Sources"
        Index["nodejs.org/dist/index.json"]
        Dist["nodejs.org/dist/version/archive"]
    end

    subgraph "Storage"
        Cache["Cache.json"]
        LFS[".gitattributes"]
        Temp["Temporary/"]
        LayoutDir["triple/NODE/major/"]
    end

    subgraph "Consumers"
        Mountain["Mountain / Maintain Build\nnode-runtime selection"]
        Cocoon["Cocoon\nextension host"]
        Rest["Rest server tree\nserve.js"]
    end

    Library --> CLI
    Library --> Download
    Library --> Assembly
    CLI --> Download
    CLI --> Serve
    Download --> Layout
    Download --> Network
    Download --> Tasks
    Index --> Network
    Dist --> Network
    Tasks --> Cache
    Tasks --> Temp
    Tasks --> LayoutDir
    Layout --> LFS
    LayoutDir --> Serve
    LayoutDir --> Mountain
    Mountain --> Cocoon
    Serve --> Rest
```

---

## Key Modules 🧩

| Path                                                                         | Description                                                                                                                    |
| :--------------------------------------------------------------------------- | :----------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                                            | Crate root; declares `Assembly`, `Boundary`, `CLI`, `Download`                                                                 |
| `Configuration/Source/Main.rs`                                               | [`SideCar`][SideCar] 🚃 binary entry: parses and dispatches the [`SideCar`][SideCar] CLI                                       |
| `Configuration/Source/Bin/Download.rs`                                       | `Download` binary entry: `CLI::Download::Root` to `CLI::Download::Run`                                                         |
| `Configuration/Source/Serve.rs`                                              | `SideCarServe` binary entry: `CLI::Serve::Root` to `CLI::Serve::Run`                                                           |
| `Configuration/Source/CLI.rs`                                                | Parser trees and dispatch declarations                                                                                         |
| `Configuration/Source/CLI/Root.rs`                                           | [`SideCar`][SideCar] 🚃 clap root with one optional `Verb`                                                                     |
| `Configuration/Source/CLI/Verb.rs`                                           | `Vendor` verb                                                                                                                  |
| `Configuration/Source/CLI/Run.rs`                                            | Dispatches `None` or `Vendor` to `Download::Fn`                                                                                |
| `Configuration/Source/CLI/Version.rs`                                        | Build identity printed by `--version`                                                                                          |
| `Configuration/Source/CLI/Download/Root.rs`                                  | `Download` clap root                                                                                                           |
| `Configuration/Source/CLI/Download/Verb.rs`                                  | `Vendor` verb                                                                                                                  |
| `Configuration/Source/CLI/Download/Run.rs`                                   | Dispatches `None` or `Vendor` to `Download::Fn`                                                                                |
| `Configuration/Source/CLI/Serve/Root.rs`                                     | `SideCarServe` clap root                                                                                                       |
| `Configuration/Source/CLI/Serve/Verb.rs`                                     | `Serve --Tree --Node --Port`                                                                                                   |
| `Configuration/Source/CLI/Serve/Run.rs`                                      | Resolves the tree and Node, spawns `serve.js`, propagates exit status                                                          |
| `Configuration/Source/CLI/Serve/Run/Support/Binary/Node.rs`                  | Node precedence: `--Node`, `Node`, vendored, `PATH`                                                                            |
| `Configuration/Source/CLI/Serve/Run/Support/Binary/ResolveNode.rs`           | Precedence resolver and refusals                                                                                               |
| `Configuration/Source/CLI/Serve/Run/Support/Binary/Vendored.rs`              | Highest vendored `NODE/<version>/bin/node` (or `NODE/<version>/bin/node.exe` on Windows) for the current triple                |
| `Configuration/Source/CLI/Serve/Run/Support/Binary/SelectVendored.rs`        | Pick the highest-sorting version directory holding the binary                                                                  |
| `Configuration/Source/CLI/Serve/Run/Support/Binary/Triple.rs`                | `{ARCH}-{OS}` target-triple mapping                                                                                            |
| `Configuration/Source/CLI/Serve/Run/Support/Directory/Tree.rs`               | `--Tree`, `LandTree`, or the current directory when it holds `serve.js`                                                        |
| `Configuration/Source/CLI/Serve/Run/Support/Path/OnPath.rs`                  | `node` on `PATH`                                                                                                               |
| `Configuration/Source/CLI/Serve/Run/Support/Path/Suffixes.rs`                | `PATHEXT` suffixes on Windows; the platform executable suffix elsewhere                                                        |
| `Configuration/Source/Download.rs`                                           | Vendoring pipeline entry: telemetry, logger, layout, cache, index, tasks, cache save                                           |
| `Configuration/Source/Download/Support/Layout/GetPlatformMatrix.rs`          | Five target triples                                                                                                            |
| `Configuration/Source/Download/Support/Layout/GetSidecarsToFetch.rs`         | `NODE` majors `24` down to `16`                                                                                                |
| `Configuration/Source/Download/Support/Layout/GetBaseSidecarDirectory.rs`    | Resolve the crate root from the executable                                                                                     |
| `Configuration/Source/Download/Support/Layout/FindBaseSidecarDirectory.rs`   | Walk up to the crate root                                                                                                      |
| `Configuration/Source/Download/Support/Layout/UpdateGitattributes.rs`        | Create or append missing LFS rules                                                                                             |
| `Configuration/Source/Download/Support/Network/FetchNodeVersions.rs`         | GET `https://nodejs.org/dist/index.json`                                                                                       |
| `Configuration/Source/Download/Support/Network/ResolveLatestPatchVersion.rs` | First index entry starting `v<Major>.`                                                                                         |
| `Configuration/Source/Download/Support/Network/DownloadFile.rs`              | Stream to disk, check `Content-Length`, verify the checksum                                                                    |
| `Configuration/Source/Download/Support/Network/VerifyChecksum.rs`            | Compare against the sibling `SHASUMS256.txt`; remove a mismatched file                                                         |
| `Configuration/Source/Download/Support/Network/SHA256File.rs`                | Lower-case hex SHA-256 in `64 KiB` chunks                                                                                      |
| `Configuration/Source/Download/Support/Network/ParseChecksum.rs`             | Find the digest for one archive name                                                                                           |
| `Configuration/Source/Download/Support/Tasks/ProcessDownloadTask.rs`         | Download, extract, install, and record the cache                                                                               |
| `Configuration/Source/Download/Support/Tasks/ExtractArchive.rs`              | Full ZIP or tar.gz extraction                                                                                                  |
| `Configuration/Source/Download/Support/Tasks/DownloadCache.rs`               | `Cache.json` schema, load, and save                                                                                            |
| `Configuration/Source/Download/RequestTimeout.rs`                            | `600 s` total request timeout                                                                                                  |
| `Configuration/Source/Download/ConnectTimeout.rs`                            | `30 s` connect timeout                                                                                                         |
| `Configuration/Source/Download/Logger.rs`                                    | `RUST_LOG`-driven coloured logger                                                                                              |
| `Configuration/Source/Assembly.rs`                                           | Composite assembly: materials `Download`, `Extract`, `SideCarProcess`; requires `clock`, `filesystem`; provides `node-runtime` |
| `Configuration/Source/Boundary.rs`                                           | Product-plane boundary gate                                                                                                    |
| `Configuration/Source/Template.rs`                                           | Local `S!` lexemes                                                                                                             |
| `Configuration/Build.rs`                                                     | Emits the package version and build identity                                                                                   |
| `Test/Runtime.rs`                                                            | CLI, version, and serve entry gates                                                                                            |
| `Test/Assembly.rs`, `Test/Boundary.rs`                                       | Assembly and boundary tests                                                                                                    |
| `Cache.json`                                                                 | Download cache: `<triple>/NODE/<major>` to full version                                                                        |
| `.gitattributes`                                                             | Git LFS rules for vendored binaries and `Target/` outputs                                                                      |
| `Temporary/`                                                                 | Archive staging; per-task temporary directories                                                                                |
| `Source/Template.rs`                                                         | Index-card template collected by `Maintain Template`                                                                           |

---

## Data Flow 🔄

```mermaid
sequenceDiagram
    participant Dev as Developer / CI
    participant Tool as Download / SideCar
    participant Index as nodejs.org index.json
    participant Dist as nodejs.org archive
    participant Cache as Cache.json
    participant Store as triple/NODE/major

    Dev->>Tool: Download (or SideCar Vendor)
    Tool->>Cache: Load Cache.json
    Tool->>Index: GET /dist/index.json
    Index-->>Tool: version entries (newest first)
    Tool->>Tool: ResolveLatestPatchVersion per major
    alt cached version equals resolved latest patch
        Tool->>Tool: Skip
    else missing or newer patch
        Tool->>Dist: GET /dist/version/archive
        Dist-->>Tool: archive stream
        Tool->>Tool: Content-Length check and SHASUMS256.txt verification
        Tool->>Tool: Extract archive
        Tool->>Store: Install triple/NODE/major
        Tool->>Cache: Record resolved version
    end
    Tool->>Cache: Save Cache.json
```

**Build-time selection:**

1. `Maintain Build` reads `NODE_VERSION` (from `--NodeVersion` or the
   `NODE_VERSION` environment variable).
2. It detects the host target triple with `BuildTarget::Detect::Fn`.
3. It copies the host binary from this Element's `<triple>/NODE/<version>/`
   tree: `<triple>/NODE/<version>/node.exe` on Windows or
   `<triple>/NODE/<version>/bin/node` on Unix.
4. The staged file is `node-<triple><EXE_SUFFIX>` under
   [`Mountain`][Mountain] ⛰️'s Binary staging directory, and
   [`Mountain`][Mountain] ⛰️'s Tauri configuration points `bundle.externalBin`
   at the staged `node` binary.
5. A missing source refuses the build with a message naming the missing
   `<triple>/NODE/<version>` path.

**Launch flow:**

1. `SideCarServe` resolves the tree (`--Tree`, `LandTree`, or the current
   directory when it holds `serve.js`).
2. It refuses a tree without `serve.js`.
3. It resolves the Node binary (`--Node`, `Node`, the vendored highest
   `NODE/<version>/bin/node` or `NODE/<version>/bin/node.exe` on Windows, then
   `node` on `PATH`).
4. It runs `serve.js --port <Port> --without-connection-token` in the tree and
   exits with the child's status.

---

## CLI Surface 🧭

| Binary                  | Verb                         | Flags                                                   | Behavior                                                 |
| :---------------------- | :--------------------------- | :------------------------------------------------------ | :------------------------------------------------------- |
| [`SideCar`][SideCar] 🚃 | `Vendor` (default when bare) | None                                                    | Runs `Download::Fn`                                      |
| `Download`              | `Vendor` (default when bare) | None                                                    | Runs `Download::Fn`                                      |
| `SideCarServe`          | `Serve` (default when bare)  | `--Tree`/`--tree`, `--Node`/`--node`, `--Port`/`--port` | Resolves Node and tree, runs `serve.js`, propagates exit |
| All three               | `--version`                  | None                                                    | Prints the build identity                                |

Verbs are PascalCase and written explicitly in the parser; a lowercase verb
spelling is refused. `--version` prints `LAND_BUILD_IDENTITY` when the build
script emitted it, otherwise `CARGO_PKG_VERSION`. A missing verb dispatches the
declared default verb (`Vendor` for [`SideCar`][SideCar] 🚃 and `Download`,
`Serve` for `SideCarServe`). `Download` and `SideCarServe` print
`Error: <cause>` to standard error and exit `1` on a dispatch failure.

---

## Integration Points 🔌

| Connecting Element                                        | Direction             | Mechanism                               | Description                                                                                                                                                                                                                                                 |
| :-------------------------------------------------------- | :-------------------- | :-------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ / [**Maintain**][Maintain] 💪🏻 | Consumer (build time) | `NODE_VERSION`, `node-runtime` provider | `Maintain Build` stages the host `Node.js` binary from this Element's `<triple>/NODE/<version>/` tree into [`Mountain`][Mountain]'s Binary staging directory; the `Assembly` provides `node-runtime` to the Land graph. A missing binary refuses the build. |
| [**Rest**][Rest] ⛱️                                       | Consumer              | `SideCarServe --Tree`                   | `SideCarServe` launches the `serve.js` tree that [`Rest`][Rest] produced with `--port <Port> --without-connection-token`.                                                                                                                                   |
| [**Cocoon**][Cocoon] 🦋                                   | Runtime dependency    | Vendored `Node.js` binary               | [`Mountain`][Mountain] ⛰️ spawns [`Cocoon`][Cocoon] on the vendored `Node.js` binary selected for the target triple.                                                                                                                                        |
| [**Water**][Water] 💧                                     | Related               | None                                    | [`Water`][Water] is the retired VS Code parity research archive excluded from the root Cargo workspace; it is not a dependency of [`SideCar`][SideCar] 🚃.                                                                                                  |
| [**Mist**][Mist] 🌫️                                       | Separate Element      | None                                    | [`Mist`][Mist] provides DNS isolation and the local WebSocket transport; [`SideCar`][SideCar] 🚃 does not depend on [`Mist`][Mist].                                                                                                                         |

[`SideCar`][SideCar] 🚃 is not an extension host or a daemon process.
[`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁 are the sidecar processes
[`Mountain`][Mountain] ⛰️ orchestrates; [`SideCar`][SideCar] 🚃 supplies the
`Node.js` runtime they run on.

---

## Configuration ⚙️

| Parameter            | Convention / Value                                                                                                                | Description                                                    |
| :------------------- | :-------------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------- |
| Directory layout     | `<triple>/NODE/<major>/`                                                                                                          | Full official distribution per target triple and major version |
| Target triples       | `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`  | Fixed in `GetPlatformMatrix::Fn`                               |
| Node majors          | `16` through `24`                                                                                                                 | Fixed in `GetSidecarsToFetch::Fn`                              |
| Cache file           | `Cache.json`                                                                                                                      | `Entries` map from `<triple>/NODE/<major>` to full version     |
| Git LFS              | `.gitattributes`                                                                                                                  | Managed by `UpdateGitattributes::Fn`                           |
| Request timeout      | `600 s`                                                                                                                           | Shared HTTP client total request timeout                       |
| Connect timeout      | `30 s`                                                                                                                            | Shared HTTP client connect timeout                             |
| Concurrency          | `min(num_cpus, 8)`                                                                                                                | Concurrent download tasks                                      |
| Log level            | `RUST_LOG` (default `info`)                                                                                                       | `Logger::Fn` reads the environment variable                    |
| Node selection       | `--Node`, `Node`, vendored highest `NODE/<version>/bin/node` (or `NODE/<version>/bin/node.exe` on Windows), then `node` on `PATH` | `SideCarServe` precedence                                      |
| Tree selection       | `--Tree`, `LandTree`, then the current directory when it holds `serve.js`                                                         | `SideCarServe` precedence                                      |
| Port                 | `--Port`, `Port`, then `8145`                                                                                                     | `SideCarServe` default                                         |
| `serve.js` arguments | `--port <Port> --without-connection-token`                                                                                        | Passed to the child                                            |
| Build version input  | `NODE_VERSION` (from `--NodeVersion` or the environment)                                                                          | `Maintain Build` staging input                                 |
| Version identity     | `LAND_BUILD_IDENTITY` or `CARGO_PKG_VERSION`                                                                                      | Printed by `--version`                                         |

`Download::Fn` initializes telemetry once with `Tier::SideCar`. Telemetry is
OTLP-only and dev-opt-in; capture is a no-op in release or when capture is off.

---

## Limits ⚠️

- Checksum verification runs against the sibling `SHASUMS256.txt` when the host
  publishes it; a host without that file skips verification with a warning. A
  missing entry or a digest mismatch is an error, and a mismatched file is
  removed.
- Only `NODE` and the five triples in `GetPlatformMatrix::Fn` are vendored;
  adding a runtime or platform is a code edit.
- Extraction failures and partial downloads propagate as `anyhow` errors; there
  is no partial-extraction recovery and no retry.
- `GetBaseSidecarDirectory::Fn` resolves the crate root by walking up from the
  executable; it refuses when no crate marker is found.
- Any failed, cancelled, or panicked download task yields one aggregate error
  and a non-zero exit; no usable sidecar set is guaranteed.
- `Cache.json` load recovers from a missing, unreadable, or malformed file with
  an empty cache; malformed includes an unknown top-level field, a missing or
  wrong-typed `Entries` and a key or value that fails validation. Save refuses
  an invalid entry and atomically rewrites the whole file with entries sorted by
  key; `Cache.json` is the checked-in external manifest consumed by Maintain,
  not internal derived state.
- `SideCarServe` exits the process with the child's status; a resolution or
  start failure prints `Error: ...` and exits `1`.
- The `SideCarServe` launch test uses a POSIX shell script as the fake Node
  child, so it runs on Unix only; the refusal tests run everywhere.
- [`SideCar`][SideCar] 🚃 is a separate Element from the [`Cocoon`][Cocoon] 🦋
  and [`Air`][Air] 🪁 sidecar processes; it supplies their `Node.js` runtime and
  does not orchestrate them.
- Telemetry capture is a no-op in release builds or when capture is off.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/SideCar) |
[Report an Issue](https://github.com/CodeEditorLand/SideCar/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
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
