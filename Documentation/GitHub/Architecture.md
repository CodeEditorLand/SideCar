<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				SideCar&#x2001;🚃
			</h3>
		</td>
	</tr>
</table>

---

# [`SideCar`][SideCar] 🚃 Architecture

[`SideCar`][SideCar] 🚃 is the vendored `Node.js` runtime manager for
[`Land`][Land] 🏞️:

- Vendors official `Node.js` distributions per target triple and major version
- Maintains `Cache.json` and `.gitattributes` Git LFS rules
- Ships the `Download`, [`SideCar`][SideCar] 🚃, and `SideCarServe` binaries
- Launches [`Rest`][Rest] ⛱️'s `serve.js` server tree with the resolved
  `Node.js`

[`SideCar`][SideCar] 🚃 is a separate Element from the sidecar processes
[`Mountain`][Mountain] ⛰️ orchestrates ([`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁).
[`SideCar`][SideCar] 🚃 supplies the `Node.js` runtime those processes run on;
it is not itself an extension-host or daemon process.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Binary Resolution](#binary-resolution)
4. [Download System](#download-system)
5. [Supported Platforms](#supported-platforms)
6. [Caching Strategy](#caching-strategy)
7. [Server Launcher](#server-launcher)
8. [Shim Compatibility](#shim-compatibility)
9. [Related Documentation](#related-documentation)

---

```mermaid
graph TB
    subgraph SideCar["SideCar - Vendored Node.js Runtime Manager"]
        DL["Download::Fn<br/>resolve / fetch / verify / extract"]
        CACHE["Cache.json<br/>triple/NODE/major -> version"]
        LFS[".gitattributes<br/>Git LFS rules"]
        TEMP["Temporary/<br/>archive staging"]
        SERVE["SideCarServe<br/>resolve Node + tree, run serve.js"]
        ASM["Configuration/Source/Assembly.rs<br/>provides node-runtime"]

        DL --> CACHE
        DL --> LFS
        DL --> TEMP
    end

    BUILD["Maintain Build / Mountain<br/>build-time selection"]
    NODE["nodejs.org/dist"] -->|"index + archives"| DL
    DL -->|"vendored layout"| LAYOUT["triple/NODE/major/"]
    LAYOUT -->|"selected binary"| BUILD
    LAYOUT -->|"vendored Node.js"| COCOON["Cocoon<br/>extension host"]
    LAYOUT --> SERVE
    ASM --> BUILD
    SERVE -->|"spawns"| TREE["serve.js tree<br/>--port --without-connection-token"]
```

## Overview 📋

[`SideCar`][SideCar] 🚃 is a `Rust` library and three binaries that vendor
`Node.js` runtimes and launch the node-served workbench:

- Vendors `Node.js` majors `16` through `24` for five target triples
- Downloads from `https://nodejs.org/dist/`, verifies each archive against the
  sibling `SHASUMS256.txt`, and installs into `<triple>/NODE/<major>/`
- Records resolved versions in `Cache.json` and keeps Git LFS rules current in
  `.gitattributes`
- `SideCarServe` resolves a `Node.js` binary and a tree holding `serve.js` and
  runs `serve.js --port <Port> --without-connection-token`

| Attribute        | Value                                                                                                                                                                           |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language         | `Rust` (edition 2024)                                                                                                                                                           |
| Crate type       | Library + three binaries (`Download`, [`SideCar`][SideCar] 🚃, `SideCarServe`)                                                                                                  |
| Workspace crates | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Hosted`, `Lexeme`                                                                                                         |
| External crates  | `anyhow`, `bbtree`, `clap`, `colored`, `env_logger`, `flate2`, `futures`, `log`, `num_cpus`, `reqwest`, `serde`, `serde_json`, `tar`, `tempfile`, `tokio`, `toml`, `zip`        |
| Consumers        | [`Mountain`][Mountain] ⛰️ / [`Maintain`][Maintain] 💪🏻 build pipeline (`node-runtime` provider), [`Rest`][Rest] ⛱️ server tree via `SideCarServe`, [`Cocoon`][Cocoon] 🦋 runtime |
| Storage          | `Cache.json`, `.gitattributes`, `Temporary/`, `<triple>/NODE/<major>/`                                                                                                          |
| Runtime          | Not a long-running process; `Download` and [`SideCar`][SideCar] 🚃 vendor, `SideCarServe` launches                                                                              |

---

## Architecture 🏗️

```text
+----------------------------------------------------------------------+
|                              SideCar                                  |
|                                                                       |
|  CLI (clap)                                                           |
|   +-- SideCar / Download: Vendor (default) -> Download::Fn            |
|   +-- SideCarServe: Serve --Tree --Node --Port                        |
|                                                                       |
|  Download::Fn                                                         |
|   +-- Layout: base dir, platform matrix, NODE majors, .gitattributes  |
|   +-- Network: index.json, SHASUMS256.txt, archive download           |
|   +-- Tasks: download task, extract, cache, install                   |
|                                                                       |
|  Library: Assembly, Boundary, CLI, Download                           |
+----------------------------------------------------------------------+
```

### Module Map 🗺️

| Path                                                                         | Purpose                                                                                                                        |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Library.rs`                                            | Crate root; declares `Assembly`, `Boundary`, `CLI`, `Download`                                                                 |
| `Configuration/Source/Main.rs`                                               | [`SideCar`][SideCar] 🚃 binary: parses and dispatches the [`SideCar`][SideCar] CLI                                             |
| `Configuration/Source/Bin/Download.rs`                                       | `Download` binary: `CLI::Download::Root` to `CLI::Download::Run`                                                               |
| `Configuration/Source/Serve.rs`                                              | `SideCarServe` binary: `CLI::Serve::Root` to `CLI::Serve::Run`                                                                 |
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
| `Configuration/Source/CLI/Serve/Run/Support/Binary/Vendored.rs`              | Highest vendored `NODE/<version>/bin/node` (or `node.exe` at the version root on Windows), selected by `Hosted::Platform::Node::Select_Vendored` for the triple from `Hosted::Platform::Target::Triple` |
| `Configuration/Source/CLI/Serve/Run/Support/Directory/Tree.rs`               | `--Tree`, `LandTree`, or the current directory when it holds `serve.js`                                                        |
| `Configuration/Source/CLI/Serve/Run/Support/Path/OnPath.rs`                  | `node` on `PATH`                                                                                                               |
| `Configuration/Source/Download.rs`                                           | Vendoring pipeline entry: telemetry, logger, layout, cache, index, tasks, cache save                                           |
| `Configuration/Source/Download/Support/Layout/GetPlatformMatrix.rs`          | Five vendored rows: triples from `Hosted::Platform::Target::Triple`, product identifier/archive facts                          |
| `Configuration/Source/Download/Support/Layout/GetSidecarsToFetch.rs`         | `NODE` majors `24` down to `16`                                                                                                |
| `Configuration/Source/Download/Support/Layout/GetBaseSidecarDirectory.rs`    | Resolve the crate root from the executable                                                                                     |
| `Configuration/Source/Download/Support/Layout/FindBaseSidecarDirectory.rs`   | Walk up to the crate root                                                                                                      |
| `Configuration/Source/Download/Support/Layout/UpdateGitattributes.rs`        | Create or append missing LFS rules                                                                                             |
| `Configuration/Source/Download/Support/Network/FetchNodeVersions.rs`         | GET `https://nodejs.org/dist/index.json`                                                                                       |
| `Configuration/Source/Download/Support/Network/ResolveLatestPatchVersion.rs` | First index entry starting `v<Major>.`                                                                                         |
| `Configuration/Source/Download/Support/Network/DownloadFile.rs`              | Stream to disk, check `Content-Length`, verify the checksum                                                                    |
| `Configuration/Source/Download/Support/Network/VerifyChecksum.rs`            | Compare against the sibling `SHASUMS256.txt`; remove a mismatched file                                                         |
| `Configuration/Source/Download/Support/Network/SHA256File.rs`                | Lower-case hex SHA-256 via `Hosted::Digest::File::Fn`                                                                          |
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

## Binary Resolution 🔬

### Vendoring Resolution 📦

`Download::Fn` (also run by the [`SideCar`][SideCar] 🚃 binary's default
`Vendor` verb) resolves each requested major to the latest patch published on
`nodejs.org`:

```text
GetPlatformMatrix::Fn -> five rows (triples from Hosted::Platform::Target::Triple)
GetSidecarsToFetch::Fn -> NODE majors 24..16
    |
    v
FetchNodeVersions::Fn -> GET https://nodejs.org/dist/index.json
    |
    v
For each triple and major:
    ResolveLatestPatchVersion::Fn -> first entry starting with v<Major>.
    Cache key = <triple>/NODE/<major>
    |
    +-- cached version equals resolved latest patch -> skip
    |
    +-- missing or newer patch -> build DownloadTask:
            archive = node-<fullVersion>-<DownloadIdentifier>.<ext>
            url     = https://nodejs.org/dist/<fullVersion>/<archive>
            folder  = node-<fullVersion>-<DownloadIdentifier>
            dest    = <base>/<triple>/NODE/<major>
    |
    v
ProcessDownloadTask::Fn -> download, verify, extract, install, cache
```

The version index is ordered newest first, so the first entry that starts with
`v<Major>.` is the latest patch for that major. The dot after the major keeps
`2` from matching `v22.x`.

### SideCarServe Node Resolution 🧭

`SideCarServe` resolves the `Node.js` binary in this order:

1. `--Node <path>`; the path must be a file or the launcher refuses
2. The `Node` environment variable when it names a file
3. The vendored `NODE/<version>/bin/node` (or `NODE/<version>/bin/node.exe` on
   Windows) for the current target triple, picking the highest-sorting version
   directory
4. `node` found on `PATH`

On Windows, `PATH` probing honors every `PATHEXT` entry in order and falls back
to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset or empty. When none of the four
sources resolves, the launcher refuses with a message naming the four options.

```mermaid
flowchart TD
    A["--Node"] --> B{"is a file?"}
    B -- "yes" --> Z["Use it"]
    B -- "no" --> X["Refuse: --Node ... is not a file"]
    C["Node env"] --> D{"is a file?"}
    D -- "yes" --> Z
    D -- "no" --> E["Vendored NODE/<version>/bin/node<br/>(node.exe on Windows)"]
    E -- "found" --> Z
    E -- "missing" --> F["node on PATH"]
    F -- "found" --> Z
    F -- "missing" --> Y["Refuse: no node"]
```

### Tree and Port Resolution 📁

- Tree: `--Tree <dir>`, then `LandTree`, then the current directory when it
  holds `serve.js`. A tree without `serve.js` is refused with a message saying
  to run `Rest Server` first.
- Port: `--Port <port>`, then the `Port` environment variable, then `8145`.
- The launcher runs `serve.js --port <Port> --without-connection-token` in the
  tree and exits with the child's status. A child that cannot start is reported
  as an error and the binary exits `1`.

---

## Download System 📦

| Operation       | Description                                                                                                                                                                      |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Version index   | GET the version index at `https://nodejs.org/dist/index.json`; only the `version` field is read                                                                                  |
| Platform matrix | Five target triples with a download identifier and archive extension                                                                                                             |
| Major matrix    | `NODE` majors `16` through `24`                                                                                                                                                  |
| Cache check     | A `<triple>/NODE/<major>` entry whose cached version equals the resolved latest patch is skipped                                                                                 |
| Download        | Streamed to a per-task temporary directory inside `Temporary/`; a stream shorter than its advertised `Content-Length` fails                                                      |
| Checksum        | Fetches the sibling `SHASUMS256.txt`; a missing entry or digest mismatch is an error and a mismatched file is removed; a host without the file skips verification with a warning |
| Extraction      | `zip` for Windows, `tar.gz` elsewhere; full extraction; a missing extracted folder is an error                                                                                   |
| Install         | Removes the old destination, then renames the extracted folder into `<triple>/NODE/<major>`                                                                                      |
| Git LFS         | Creates `.gitattributes` or appends only the missing rules                                                                                                                       |
| Concurrency     | `num_cpus::get().min(8)` concurrent download tasks                                                                                                                               |
| Failure         | Any failed, cancelled, or panicked task yields one aggregate error naming the failing count; the process exits non-zero                                                          |
| HTTP timeouts   | `600 s` total request timeout and `30 s` connect timeout; a zero duration is refused before any download                                                                         |
| Logging         | `RUST_LOG`, default `info`; a coloured `[Download]` tag                                                                                                                          |
| Telemetry       | `Common::Telemetry::Initialize::Fn(Tier::SideCar)` once in `Download::Fn`; OTLP-only and dev-opt-in                                                                              |

### Download Flow 📋

1. `Download::Fn` initializes telemetry once and sets the logger.
2. `GetBaseSidecarDirectory::Fn` walks up from the executable to the crate root.
3. `UpdateGitattributes::Fn` creates `.gitattributes` or appends missing LFS
   rules.
4. `Temporary/` is created and `Cache.json` is loaded; a missing, unreadable, or
   malformed cache yields an empty cache with a warning.
5. `FetchNodeVersions::Fn` reads the `nodejs.org` version index.
6. For each triple and major, the latest patch is resolved and compared with the
   cache; missing or outdated entries become download tasks.
7. Tasks run concurrently: download, verify, extract, install, and record the
   resolved version in the cache.
8. Any task failure aborts the run with one aggregate error; otherwise
   `Cache.json` is saved.

---

## Supported Platforms ⚙️

| Target Triple               | Download Identifier | Archive  |
| --------------------------- | ------------------- | -------- |
| `x86_64-pc-windows-msvc`    | `win-x64`           | `zip`    |
| `x86_64-unknown-linux-gnu`  | `linux-x64`         | `tar.gz` |
| `aarch64-unknown-linux-gnu` | `linux-arm64`       | `tar.gz` |
| `x86_64-apple-darwin`       | `darwin-x64`        | `tar.gz` |
| `aarch64-apple-darwin`      | `darwin-arm64`      | `tar.gz` |

The matrix is fixed in `GetPlatformMatrix::Fn`: each row's triple is mapped from
`Hosted::Platform::Target::Triple` (the one platform table owner) by its OS and
architecture; the download identifier and archive extension are SideCar product
facts stated once in `GetPlatformMatrix::Fn`. Adding a platform is a code edit
there.

---

## Caching Strategy ⚙️

[`SideCar`][SideCar] 🚃 maintains a JSON cache manifest at `Cache.json`:

```json
{
	"Entries": {
		"aarch64-apple-darwin/NODE/24": "v24.24.0",
		"x86_64-pc-windows-msvc/NODE/22": "v22.24.0"
	}
}
```

| Field     | Value                   | Description                              |
| --------- | ----------------------- | ---------------------------------------- |
| `Entries` | Map                     | Cache contents                           |
| Key       | `<triple>/NODE/<major>` | Identifies one runtime slot              |
| Value     | Full version string     | The version last downloaded successfully |

Cache behavior:

- `DownloadCache::TasksDownloadCache::Load` recovers from a missing, unreadable,
  or malformed file with an empty cache and a warning; malformed includes an
  unknown top-level field, a missing or wrong-typed `Entries`, and any key that
  is not three non-empty `/`-separated segments or an empty version.
- A task is skipped when the resolved latest patch equals the cached version.
- A newer patch removes the old destination, installs the new tree, and updates
  the entry.
- `DownloadCache::TasksDownloadCache::Save` writes tab-indented JSON with
  entries sorted alphabetically by key through `Hosted::File::WriteChangedBytes`
  (atomic replace; unchanged bytes are not rewritten), refuses an invalid entry,
  and propagates a write failure as an error.
- `Cache.json` carries entries for majors `16` through `24` across the five
  triples. A populated `<triple>/NODE/<major>/` tree is produced by a vendor
  run; the repository keeps placeholder directories and the cache manifest.

---

## Server Launcher 🚀

`SideCarServe` is the node-server launcher. It resolves the `Node.js` binary and
the tree, then runs `serve.js` in the tree:

| Input           | Resolution                                                                                                                        |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Node binary     | `--Node`, `Node`, vendored highest `NODE/<version>/bin/node` (or `NODE/<version>/bin/node.exe` on Windows), then `node` on `PATH` |
| Tree            | `--Tree`, `LandTree`, then the current directory when it holds `serve.js`                                                         |
| Port            | `--Port`, `Port`, then `8145`                                                                                                     |
| `serve.js` args | `--port <Port> --without-connection-token`                                                                                        |
| Exit            | A running child's exit status is propagated; a resolution or start failure prints `Error: ...` and exits `1`                      |

The `Serve` verb accepts `--Tree`/`--tree`, `--Node`/`--node`, and
`--Port`/`--port`. Verbs are PascalCase (`Vendor`, `Serve`); a lowercase verb
spelling is refused by the parser.

Refusals:

- A tree without `serve.js` is refused with a message saying to run
  `Rest Server` first.
- An explicit `--Node` that is not a file is refused with
  `--Node <path> is not a file`.
- When no Node source resolves, the launcher reports
  `no node: pass --Node <file>, set Node, vendor a Node build, or install node on PATH`.
- A child that cannot start is reported as `could not start <node>: <cause>`.

---

## Shim Compatibility 🛡️

| Low-Level Shim                                 | Coverage Shim                      |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the [`Land`][Land] 🏞️ deep-shim interception system. The
> shim intercepts `VS Code` engine events at both the `JavaScript` prototype
> level (orange) and the application service level (blue). Gated behind
> `TierShim` env var (default: `None` - zero overhead). See the [Shim
> documentation][Shim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📖

- [Mountain][MountainArchitecture] ⛰️ - main backend (build-time binary
  consumer)
- [Mist][MistArchitecture] 🌫️ - DNS isolation and local WebSocket transport
  (separate Element; not a dependency)
- [Rest][RestArchitecture] ⛱️ - server tree launched by `SideCarServe`
- [BuildPipeline][BuildPipeline] - build pipeline integration
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/SideCar) |
[Report an Issue](https://github.com/CodeEditorLand/SideCar/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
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
[MistArchitecture]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[MountainArchitecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[RestArchitecture]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/Architecture.md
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
