//! # SideCar::Download: universal sidecar vendor
//!
//! ## Contract
//!
//! - `Fn() -> Result<()>`: initialises telemetry once (`Tier::SideCar`), sets
//!   the logger, resolves the base directory, updates `.gitattributes`, loads
//!   `Cache.json`, fetches the Node.js index, and concurrently downloads,
//!   extracts and installs every missing or outdated `NODE` major (16 through
//!   24) for the five platform triples into
//!   `<Triple>/<SidecarName>/<MajorVersion>`, then saves the cache.
//! - `MUST` use the shared HTTP client with `RequestTimeout` (600 s) and
//!   `ConnectTimeout` (30 s); a zero duration is refused before any download.
//! - `MUST` fail a stream that ends before its advertised `Content-Length`
//!   (mechanism: byte-count check in `DownloadFile`).
//! - `MUST` verify each download against the sibling `SHASUMS256.txt` when that
//!   file is published beside it (Node.js dist): a missing entry or a digest
//!   mismatch is an error, and a mismatched file is removed; a host without a
//!   `SHASUMS256.txt` skips verification with a warning.
//! - Refuses any failed, cancelled or panicked task with one aggregate `anyhow`
//!   error naming the failing count (mechanism: `Result` from `Fn`).
//! - Refuses a missing extracted folder and an unresolvable major version (the
//!   latter is skipped with a warning) (mechanism: `Result` / `match`).
//! - `Logger()` reads `RUST_LOG` and defaults to `info`.
//!
//! ## Limits
//!
//! - Extraction failures and partial downloads propagate as `anyhow` errors.
//! - Only the `NODE` sidecar and the five triples in `GetPlatformMatrix` are
//!   vendored.
//!
//! Because: this is the shared pipeline entry point for both the library
//! binary and the standalone `Download` binary, and `Common::Telemetry` is
//! not idempotent, so `Fn` owns the single telemetry initialisation.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
#[path = "Template.rs"]
mod Template;

// --- Type Definitions and Structs ---

/// Platform identifiers for a single target architecture.
///
/// Holds all identifiers needed to construct download URLs and target paths
/// for a given platform.
#[derive(Clone, Debug)]
struct PlatformTarget {
	/// The identifier used in the download URL (e.g., "win-x64",
	/// "linux-arm64").
	DownloadIdentifier:String,

	/// The file extension of the archive (e.g., "zip", "tar.gz").
	ArchiveExtension:String,

	/// The official Tauri target triple for this platform (e.g.,
	/// "x86_64-pc-windows-msvc").
	TauriTargetTriple:String,
}

/// Defines the type of archive being handled, which determines the extraction
/// logic.
#[derive(Clone, Debug, PartialEq)]
enum ArchiveType {
	/// A ZIP archive (Windows distributions).
	Zip,

	/// A gzip-compressed tar archive (Linux and macOS distributions).
	TarGz,
}

/// A single Node.js version entry from the official `nodejs.org` index.
///
/// Deserialized from the JSON response returned by the versions endpoint.
#[derive(Deserialize, Debug)]
struct NodeVersionInfo {
	/// The full release version string (e.g., `"v24.0.0"`).
	version:String,
}

/// Parameters for a single download-and-install operation.
///
/// Created for each binary that needs downloading. Provides all paths,
/// identifiers, and archive metadata needed by [`ProcessDownloadTask`].
#[derive(Clone, Debug)]
struct DownloadTask {
	/// The name of the sidecar (e.g., "NODE").
	SidecarName:String,

	/// The major version string requested (e.g., "24").
	MajorVersion:String,

	/// The full, resolved version string (e.g., "v24.0.0").
	FullVersion:String,

	/// The complete URL to download the archive from.
	DownloadURL:String,

	/// The directory where temporary folders for this task will be created.
	TempParentDirectory:PathBuf,

	/// The final destination directory for the extracted binaries.
	DestinationDirectory:PathBuf,

	/// The type of archive to be downloaded.
	ArchiveType:ArchiveType,

	/// The name of the root folder inside the archive once extracted.
	ExtractedFolderName:String,

	/// The Tauri target triple for this download task.
	TauriTargetTriple:String,
}

/// Schema for the `Cache.json` file.
///
/// Maps a composite key (sidecar/version/platform) to the full version string
/// that was last downloaded successfully.
#[derive(Serialize, Deserialize, Debug, Default)]
struct DownloadCache {
	/// The core data structure for the cache.
	/// Key: A unique string like "x86_64-pc-windows-msvc/NODE/24".
	/// Value: The full version string, like "v24.0.0".
	Entries:HashMap<String, String>,
}

impl DownloadCache {
	/// Loads the cache from the `Cache.json` file in the base sidecar
	/// directory. If the file is missing, unreadable, or malformed, it warns
	/// and returns a new, empty cache.
	fn Load(CachePath:&Path) -> Self {
		if !CachePath.exists() {
			info!("Cache file not found. A new one will be created.");

			return DownloadCache::default();
		}

		let FileContents =
			S!(Take_Ok(fs::read_to_string(CachePath), Contents, Error, {
				warn!(
					"Failed to read cache file: {}. Starting with an empty \
					 cache.",
					Error
				);

				return DownloadCache::default();
			}));

		match serde_json::from_str(&FileContents) {
			Ok(Cache) => {
				info!("Successfully loaded download cache.");

				Cache
			},

			Err(Error) => {
				warn!(
					"Failed to parse cache file: {}. Starting with an empty \
					 cache.",
					Error
				);

				DownloadCache::default()
			},
		}
	}

	/// Saves the current state of the cache to the `Cache.json` file.
	/// The JSON is pretty-printed with tabs for indentation.
	/// Entries are sorted alphabetically by key for consistency.
	fn Save(&self, CachePath:&Path) -> Result<()> {
		// Create a BBTreeMap to sort entries alphabetically by key
		let SortedEntries:BBTreeMap<_, _> = self.Entries.iter().collect();

		// Wrap the sorted entries for serialization.
		let CacheToSerialize = serde_json::json!({

			"Entries": SortedEntries
		});

		// Create an in-memory buffer to write the serialized JSON to.
		let mut Buffer = Vec::new();

		// Create a formatter that uses a tab character for indentation.
		let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"	");

		// Create a serializer with our custom formatter.
		let mut Serializer =
			serde_json::Serializer::with_formatter(&mut Buffer, Formatter);

		// Serialize the sorted cache data into the buffer.
		CacheToSerialize.serialize(&mut Serializer)?;

		// Write the buffer's contents to the actual file on disk.
		fs::write(CachePath, &Buffer).with_context(|| {
			format!("Failed to write tab-formatted cache to {:?}", CachePath)
		})?;

		Ok(())
	}
}

// --- Configuration ---

/// Returns the root directory where all sidecars will be stored.
/// This is determined dynamically by walking up from the executable's
/// location until it finds a directory holding
/// `Configuration/Source/Library.rs`, a `Cargo.toml` whose `package.name` is
/// `SideCar` beside `Configuration/Source`, or `Element/SideCar/Cargo.toml`
/// with the same name and layout; it returns that directory or the
/// `Element/SideCar` subdirectory.
/// Walks up from `StartDir` looking for the SideCar crate root.
fn FindBaseSidecarDirectory(StartDir:&Path) -> Option<PathBuf> {
	// Start from the directory containing the executable and walk up the tree.
	let mut CurrentDir = StartDir;

	loop {
		// Check A: Does Configuration/Source/Library.rs exist in current
		// directory? → return current directory
		let LibraryRsPath =
			CurrentDir.join("Configuration").join("Source").join("Library.rs");

		if LibraryRsPath.exists() {
			return Some(CurrentDir.to_path_buf());
		}

		// Check B: Does a Cargo.toml exist in current directory with
		// package.name = "SideCar"? → return current directory
		let CargoTOMLPath = CurrentDir.join("Cargo.toml");

		if CargoTOMLPath.exists() {
			match fs::read_to_string(&CargoTOMLPath) {
				Ok(CargoContents) => {
					match toml::from_str::<toml::Value>(&CargoContents) {
						Ok(Manifest) => {
							match Manifest.get("package") {
								Some(Package) => {
									match S!(TOML_Text(Package, "name")) {
										Some(PackageName) => {
											if PackageName == "SideCar" {
												// Verify that Source
												// subdirectory exists as
												// additional confirmation.
												let SourceDir = CurrentDir
													.join("Configuration")
													.join("Source");

												if SourceDir.exists() {
													return Some(
														CurrentDir
															.to_path_buf(),
													);
												}
											}
										},

										None => {},
									}
								},

								None => {},
							}
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}

		// Check C: Does Element/SideCar/Cargo.toml exist relative to current
		// directory AND does it have package.name = "SideCar"? → return
		// Element/SideCar subdirectory path
		let SubdirCargoTOMLPath =
			CurrentDir.join("Element").join("SideCar").join("Cargo.toml");

		if SubdirCargoTOMLPath.exists() {
			match fs::read_to_string(&SubdirCargoTOMLPath) {
				Ok(CargoContents) => {
					match toml::from_str::<toml::Value>(&CargoContents) {
						Ok(Manifest) => {
							match Manifest.get("package") {
								Some(Package) => {
									match S!(TOML_Text(Package, "name")) {
										Some(PackageName) => {
											if PackageName == "SideCar" {
												// Verify that the
												// Element/SideCar/
												// Configuration/Source
												// subdirectory exists.
												let SourceDir = CurrentDir
													.join("Element")
													.join("SideCar")
													.join("Configuration")
													.join("Source");

												if SourceDir.exists() {
													// Return the full path to
													// the Element/SideCar
													// subdirectory.
													return Some(
														CurrentDir
															.join("Element")
															.join("SideCar"),
													);
												}
											}
										},

										None => {},
									}
								},

								None => {},
							}
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}

		// Move up one level.
		let NextDir = match CurrentDir.parent() {
			Some(Parent) => Parent,

			None => break None,
		};

		CurrentDir = NextDir;
	}
}

/// Returns the root directory where all sidecars will be stored.
/// This is determined dynamically by walking up from the executable's
/// location until it finds a directory holding
/// `Configuration/Source/Library.rs`, a `Cargo.toml` whose `package.name` is
/// `SideCar` beside `Configuration/Source`, or `Element/SideCar/Cargo.toml`
/// with the same name and layout; it returns that directory or the
/// `Element/SideCar` subdirectory.
fn GetBaseSidecarDirectory() -> Result<PathBuf> {
	let CurrentExePath = env::current_exe()
		.context("Failed to get the path of the current executable.")?;

	let StartDir = CurrentExePath
		.parent()
		.context("Executable must be in a directory (not the root).")?;

	FindBaseSidecarDirectory(StartDir).ok_or_else(|| {
		anyhow!(
			"Could not determine the SideCar base directory. The executable \
			 should be built from within the SideCar crate or from the workspace \
			 containing Element/SideCar. Searched up from: {}",
			CurrentExePath.display()
		)
	})
}

/// Defines the matrix of platforms to target. Each entry specifies how to
/// download and identify binaries for a specific architecture.
fn GetPlatformMatrix() -> Vec<PlatformTarget> {
	vec![
		PlatformTarget {
			DownloadIdentifier:"win-x64".to_string(),

			ArchiveExtension:"zip".to_string(),

			TauriTargetTriple:"x86_64-pc-windows-msvc".to_string(),
		},
		PlatformTarget {
			DownloadIdentifier:"linux-x64".to_string(),

			ArchiveExtension:"tar.gz".to_string(),

			TauriTargetTriple:"x86_64-unknown-linux-gnu".to_string(),
		},
		PlatformTarget {
			DownloadIdentifier:"linux-arm64".to_string(),

			ArchiveExtension:"tar.gz".to_string(),

			TauriTargetTriple:"aarch64-unknown-linux-gnu".to_string(),
		},
		PlatformTarget {
			DownloadIdentifier:"darwin-x64".to_string(),

			ArchiveExtension:"tar.gz".to_string(),

			TauriTargetTriple:"x86_64-apple-darwin".to_string(),
		},
		PlatformTarget {
			DownloadIdentifier:"darwin-arm64".to_string(),

			ArchiveExtension:"tar.gz".to_string(),

			TauriTargetTriple:"aarch64-apple-darwin".to_string(),
		},
	]
}

/// Defines which sidecars and versions to fetch. This structure makes it
/// easy to add more sidecars like Deno in the future.
fn GetSidecarsToFetch() -> HashMap<String, Vec<String>> {

	let mut Sidecars = HashMap::new();

	Sidecars.insert(
		"NODE".to_string(),

		vec!["24", "23", "22", "21", "20", "19", "18", "17", "16"]
			.into_iter()
			.map(String::from)
			.collect(),
	);

	Sidecars
}

// --- Helper Functions ---

/// Environment variable that controls the log level filter.
///
/// [`Logger`] reads this variable, defaulting to `"info"` if unset. Supported
/// levels: `error`, `warn`, `info`, `debug`, `trace`.
pub const LogEnvironmentVariable:&str = "RUST_LOG";

/// Total per-request timeout for the shared vendoring HTTP client.
///
/// Node.js distribution archives are large and a slow mirror can take a
/// while, but a peer that stops responding without closing the connection
/// must not hang the vendoring process forever. Ten minutes bounds the entire
/// request (connect, response headers, and the streamed body at `DownloadFile`)
/// while leaving ample room for a legitimate large download.
pub const RequestTimeout:Duration = Duration::from_secs(600);

/// TCP/TLS connect timeout for the shared vendoring HTTP client.
///
/// Reaching the Node.js distribution host should complete quickly. Thirty
/// seconds bounds DNS resolution and a stalled handshake without rejecting a
/// slow-but-live network, and is applied to every request made with the
/// client (the version index fetch and each archive download).
pub const ConnectTimeout:Duration = Duration::from_secs(30);

/// Manages the `.gitattributes` file to ensure binaries are tracked by Git LFS.
/// If the file does not exist, it is created. If it exists, missing rules are
/// appended.
fn UpdateGitattributes(BaseDirectory:&Path) -> Result<()> {

	const AttributesHeader:&str = r#"################################################################################
# Git LFS configuration for vendored Tauri Sidecars
#
# This file tells Git to use LFS (Large File Storage) for the heavy binary
# files and modules downloaded by the sidecar vendoring script. This keeps the
# main repository history small and fast.
#
# The `-text` attribute is used to prevent Git from normalizing line endings,

# which is critical for binary files and scripts.
#
# This file is automatically managed by the sidecar vendor script.
################################################################################

# --- Rule Definitions ---"#;

	const AttributesRules:&[&str] = &[
		"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/node.exe filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/npm filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/npx filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/corepack filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npm filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npm.cmd filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npx filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npx.cmd filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/corepack filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/corepack.cmd filter=lfs diff=lfs merge=lfs -text",

		"",

		"# --- Rules for the SideCar build artifacts ---",

		"",

		"Target/debug/*.exe filter=lfs diff=lfs merge=lfs -text",

		"Target/release/*.exe filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text",

		"Target/release/SideCar filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/Download filter=lfs diff=lfs merge=lfs -text",

		"Target/release/Download filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/SideCarServe filter=lfs diff=lfs merge=lfs -text",

		"Target/release/SideCarServe filter=lfs diff=lfs merge=lfs -text",
	];

	let GitattributesPath = BaseDirectory.join(".gitattributes");

	if !GitattributesPath.exists() {
		info!("Creating .gitattributes file to track binaries with Git LFS.");

		let mut File = File::create(&GitattributesPath).with_context(|| {
			format!(
				"Failed to create .gitattributes file at {:?}",

				GitattributesPath
			)
		})?;

		writeln!(File, "{}", AttributesHeader)?;

		for Rule in AttributesRules {
			// This will write a blank line for any empty strings in the array
			writeln!(File, "{}", Rule)?;
		}
	} else {
		info!(".gitattributes file found. Verifying LFS rules...");

		let Content = fs::read_to_string(&GitattributesPath)?;

		let MissingRules:Vec<_> = AttributesRules
			.iter()

			// Filter out blank lines and comments from the check
			.filter(|rule| !rule.is_empty() && !rule.starts_with('#'))
			.filter(|rule| !Content.contains(*rule))
			.collect();

		if !MissingRules.is_empty() {
			info!(
				"Adding {} missing LFS rules to .gitattributes.",

				MissingRules.len()
			);

			let mut File = fs::OpenOptions::new()
				.append(true)
				.open(&GitattributesPath)
				.with_context(|| {
					format!(
						"Failed to open .gitattributes for appending at {:?}",

						GitattributesPath
					)
				})?;

			writeln!(
				File,

				"\n\n# --- Rules Automatically Added by Vendor Script ---"
			)?;

			for Rule in MissingRules {
				writeln!(File, "{}", Rule)?;
			}
		} else {
			info!(".gitattributes is already up to date.");
		}
	}

	Ok(())
}

// --- Core Logic ---

/// Fetches the official Node.js versions index from nodejs.org.
async fn FetchNodeVersions(Client:&Client) -> Result<Vec<NodeVersionInfo>> {

	info!("Fetching Node.js version index for resolving versions...");

	let Response = Client
		.get("https://nodejs.org/dist/index.json")
		.send()
		.await
		.context("Failed to send request to Node.js version index.")?;

	S!(Guard(
		Response.status().is_success(),

		anyhow!(
			"Received non-success status from Node.js index: {}",

			Response.status()
		)
	));

	let Versions = Response
		.json::<Vec<NodeVersionInfo>>()
		.await
		.context("Failed to parse Node.js version index JSON.")?;

	Ok(Versions)
}

/// Resolves a major version string (e.g., "22") to the first matching full
/// version in the fetched index (e.g., "v22.3.0"); the index is ordered
/// newest first, so this is the latest patch for that major.
fn ResolveLatestPatchVersion(
	MajorVersion:&str,

	AllVersions:&[NodeVersionInfo],
) -> Option<String> {

	let VersionPrefix = format!("v{}.", MajorVersion);

	AllVersions
		.iter()
		.find(|v| v.version.starts_with(&VersionPrefix))
		.map(|v| v.version.clone())
}

/// Downloads a file from a URL to a specified path.
///
/// The supplied client carries explicit total-request and connect timeouts,
/// so a stalled peer surfaces as a `reqwest` timeout error rather than hanging
/// the caller forever. Any error here is returned to `ProcessDownloadTask`,
/// which reports it and lets `Fn` fail the whole pipeline (non-zero exit).
async fn DownloadFile(
	Client:&Client,

	URL:&str,

	DestinationPath:&Path,
) -> Result<()> {

	let mut Response = Client
		.get(URL)
		.send()
		.await
		.with_context(|| {
			format!("Timed out or failed to send download request to {}", URL)
		})?
		.error_for_status()?;

	// Remember the advertised size so an early-closing stream (a partial
	// download) can never be mistaken for a successful, complete file.
	let ExpectedLength = Response.content_length();

	let mut DestinationFile =
		File::create(DestinationPath).with_context(|| {
			format!("Failed to create file at {:?}", DestinationPath)
		})?;

	let mut BytesWritten:u64 = 0;

	// Stream the download to handle large files without high memory usage.
	// A reqwest timeout is a normal error: warn with the operation, the URL
	// and the byte count, then propagate it as a failed task - never panic,
	// never silently retry in a tight loop, never report success on a stall.
	loop {
		match Response.chunk().await {
			Ok(Some(Chunk)) => {
				DestinationFile.write_all(&Chunk)?;

				BytesWritten += Chunk.len() as u64;
			},

			Ok(None) => break,

			Err(RequestError) => {
				if RequestError.is_timeout() {
					warn!(
						"      Download from {} timed out after {} byte(s); \
						 aborting this file.",
						URL, BytesWritten
					);
				} else {
					warn!(
						"      Stream from {} closed with an error after {} \
						 byte(s): {}",
						URL, BytesWritten, RequestError
					);
				}

				return Err(RequestError).with_context(|| {
					format!(
						"Failed to read download body from {} after {} byte(s)",

						URL, BytesWritten
					)
				});
			},
		}
	}

	// A stream that ends before the advertised Content-Length is a partial
	// download. Warn and fail rather than installing a truncated archive and
	// reporting success for it.
	match ExpectedLength {
		Some(Expected) => {
			if BytesWritten < Expected {
				warn!(
					"      Partial download from {}: received {} of {} \
					 byte(s); discarding.",
					URL, BytesWritten, Expected
				);

				return Err(anyhow!(
					"Partial download from {}: received {} of {} byte(s)",

					URL,

					BytesWritten,

					Expected
				));
			}
		},

		None => {},
	}

	VerifyChecksum(Client, URL, DestinationPath).await?;

	Ok(())
}

/// Parses the lower-case SHA-256 digest for `FileName` from a
/// `SHASUMS256.txt` body, if an entry names it.
fn ParseChecksum(Text:&str, FileName:&str) -> Option<String> {

	Text.lines()
		.filter_map(|Line| {
			let mut Parts = Line.split_whitespace();

			let Hash = Parts.next()?;

			let Name = Parts.next()?;

			(Name == FileName).then(|| Hash.to_ascii_lowercase())
		})
		.next()
}

/// Lower-case hex SHA-256 of the file at `Path`.
fn Sha256File(Path:&Path) -> Result<String> {

	use sha2::{Digest, Sha256};

	let mut File = File::open(Path).with_context(|| {
		format!("Failed to open {} for checksum verification", Path.display())
	})?;

	let mut Hasher = Sha256::new();

	let mut Buffer = [0u8; 64 * 1024];

	loop {
		let Read = std::io::Read::read(&mut File, &mut Buffer)
			.with_context(|| format!("Failed to hash {}", Path.display()))?;

		if Read == 0 {
			break;
		}

		Hasher.update(&Buffer[..Read]);
	}

	let Digest = Hasher.finalize();

	Ok(Digest.iter().map(|Byte| format!("{:02x}", Byte)).collect::<String>())
}

/// Verifies a downloaded file against the SHA-256 listed in the sibling
/// `SHASUMS256.txt` published beside it.
///
/// Returns `Ok(())` without verifying when the sibling file is not available
/// (a host that publishes no checksums); refuses a missing entry or a digest
/// mismatch, removing the mismatched file first.
async fn VerifyChecksum(
	Client:&Client,

	URL:&str,

	DestinationPath:&Path,
) -> Result<()> {

	let Some((Base, FileName)) = URL.rsplit_once('/') else {
		return Ok(());
	};

	let ShasumsURL = format!("{}/SHASUMS256.txt", Base);

	let Response = match Client.get(&ShasumsURL).send().await {
		Ok(Response) => Response,

		Err(Error) => {
			warn!(
				"      Checksum list {} unavailable ({}); skipping \
				 verification.",
				ShasumsURL, Error
			);

			return Ok(());
		},
	};

	if !Response.status().is_success() {
		warn!(
			"      Checksum list {} returned {}; skipping verification.",

			ShasumsURL,

			Response.status()
		);

		return Ok(());
	}

	let Text = Response.text().await.context("Failed to read checksum list")?;

	let Expected = ParseChecksum(&Text, FileName).ok_or_else(|| {
		anyhow!("No checksum entry for {} in {}", FileName, ShasumsURL)
	})?;

	let Actual = Sha256File(DestinationPath)?;

	if Actual != Expected {
		let _ = std::fs::remove_file(DestinationPath);

		return Err(anyhow!(
			"Checksum mismatch for {}: expected {}, got {}",

			FileName,

			Expected,

			Actual
		));
	}

	info!("Checksum verified for {} ({})", FileName, Actual);

	Ok(())
}

/// Extracts a downloaded archive into a target directory.
///
/// Performs a full extraction of zip or tar.gz archives to ensure a complete
/// distribution.
fn ExtractArchive(
	ArchiveType:&ArchiveType,

	ArchivePath:&Path,

	ExtractionDirectory:&Path,
) -> Result<()> {

	info!("Performing a full extraction of the archive...");

	match ArchiveType {
		ArchiveType::Zip => {
			let File = File::open(ArchivePath)?;

			let mut Archive = zip::ZipArchive::new(File)?;

			Archive.extract(ExtractionDirectory)?;
		},

		ArchiveType::TarGz => {
			let File = File::open(ArchivePath)?;

			let Decompressor = flate2::read::GzDecoder::new(File);

			let mut Archive = tar::Archive::new(Decompressor);

			Archive.unpack(ExtractionDirectory)?;
		},
	}

	Ok(())
}

/// Processes a single download task: downloads, extracts, installs, and caches.
///
/// Designed to run concurrently for multiple tasks via Tokio tasks.
async fn ProcessDownloadTask(
	Task:DownloadTask,

	Client:Client,

	Cache:Arc<Mutex<DownloadCache>>,
) -> Result<()> {

	// Create the temporary directory inside the designated "Temporary"
	// subfolder.
	let TempDirectory = Builder::new()
		.prefix("SideCar-Download-")
		.tempdir_in(&Task.TempParentDirectory)
		.context("Failed to create temporary directory.")?;

	let ArchiveName =
		Task.DownloadURL.split('/').last().unwrap_or("Download.tmp");

	let ArchivePath = TempDirectory.path().join(ArchiveName);

	info!(
		"      [{}/{}] Downloading from: {}",

		Task.TauriTargetTriple, Task.SidecarName, Task.DownloadURL
	);

	match DownloadFile(&Client, &Task.DownloadURL, &ArchivePath).await {
		Err(Error) => {
			error!(
				"      [{}/{}] Failed to download {}: {}",

				Task.TauriTargetTriple, Task.SidecarName, ArchiveName, Error
			);

			return Err(Error.into());
		},

		Ok(_) => {},
	}

	info!(
		"      [{}/{}] Extracting archive...",

		Task.TauriTargetTriple, Task.SidecarName
	);

	match ExtractArchive(&Task.ArchiveType, &ArchivePath, TempDirectory.path())

	{
		Err(Error) => {
			error!(
				"      [{}/{}] Failed to extract {}: {}",

				Task.TauriTargetTriple, Task.SidecarName, ArchiveName, Error
			);

			return Err(Error.into());
		},

		Ok(_) => {},
	}

	let ExtractedPath = TempDirectory.path().join(&Task.ExtractedFolderName);

	if !ExtractedPath.exists() {
		let ErrorMessage = format!(
			"      Could not find extracted folder: {:?}",

			ExtractedPath
		);

		error!("{}", ErrorMessage);

		return Err(anyhow!(ErrorMessage));
	}

	// If the destination directory already exists, remove it.
	if Task.DestinationDirectory.exists() {
		info!("      Removing old version at: {:?}", Task.DestinationDirectory);

		fs::remove_dir_all(&Task.DestinationDirectory)?;
	}

	// Ensure the parent of the final destination exists.
	match Task.DestinationDirectory.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	info!("      Installing to: {:?}", Task.DestinationDirectory);

	fs::rename(&ExtractedPath, &Task.DestinationDirectory).with_context(
		|| {
			format!(
				"Failed to rename/move extracted directory from {:?} to {:?}",

				ExtractedPath, Task.DestinationDirectory
			)
		},
	)?;

	// Update the cache with the new version.
	let CacheKey = format!(
		"{}/{}/{}",

		Task.TauriTargetTriple, Task.SidecarName, Task.MajorVersion
	);

	let mut LockedCache = S!(Take_Ok(Cache.lock(), Guard, Poisoned, {
		warn!(
			"      [{}/{}] Cache mutex poisoned while recording a downloaded \
			 version; recovering cache data instead of panicking.",
			Task.TauriTargetTriple, Task.SidecarName
		);

		Poisoned.into_inner()
	}));

	LockedCache.Entries.insert(CacheKey, Task.FullVersion.clone());

	info!(
		"    v{} ({}) for '{}' is now up to date.",

		Task.MajorVersion, Task.FullVersion, Task.TauriTargetTriple
	);

	Ok(())
}

/// Initialises the coloured terminal logger for the application.
///
/// Reads the log level from the [`LogEnvironmentVariable`] environment variable
/// (defaults to `"info"`), and configures [`env_logger`] with a custom format
/// that prefixes each line with a coloured `[Download]` tag and the log level.
/// Must be called once at process start before any logging macros.
///
/// ## Panics
///
/// Panics if the logger has already been initialised elsewhere in the process.
pub fn Logger() {

	let LevelText =
		env::var(LogEnvironmentVariable).unwrap_or_else(|_| "info".to_string());

	let LogLevel =
		LevelText.parse::<LevelFilter>().unwrap_or(LevelFilter::Info);

	env_logger::Builder::new()
		.filter_level(LogLevel)
		.format(|Buffer, Record| {
			let LevelStyle = match Record.level() {
				log::Level::Error => "ERROR".red().bold(),

				log::Level::Warn => "WARN".yellow().bold(),

				log::Level::Info => "INFO".green(),

				log::Level::Debug => "DEBUG".blue(),

				log::Level::Trace => "TRACE".magenta(),
			};

			writeln!(
				Buffer,

				"[{}] [{}]: {}",

				"Download".red(),

				LevelStyle,

				Record.args()
			)
		})
		.parse_default_env()
		.init();
}

/// Main entry point for the sidecar vendoring pipeline.
///
/// Initialises telemetry via [`Common::Telemetry`], sets up the logger,
/// then orchestrates the full download workflow:
///
/// 1. Resolves the base sidecar directory from configuration.
/// 2. Updates `.gitattributes` for Git LFS tracking.
/// 3. Creates a temporary downloads directory.
/// 4. Loads or initialises the download cache (`Cache.json`).
/// 5. Fetches the platform matrix and sidecar definitions.
/// 6. Downloads all required binaries concurrently.
/// 7. Extracts and places each binary in the correct output directory, cleaning
///    up temporary files on completion; each download is verified against the
///    sibling `SHASUMS256.txt` when the host publishes one.
///
/// ## Returns
///
/// `Ok(())` on success, or an [`anyhow::Error`] describing the failure.
///
/// ## Errors
///
/// Returns an [`anyhow::Error`] if any step in the pipeline fails - network
/// errors, filesystem issues, a checksum mismatch, etc.
///
/// ## Panics
///
/// Panics if the Tokio runtime fails to initialise (the `#[tokio::main]`
/// attribute handles runtime creation).
#[tokio::main]
pub async fn Fn() -> Result<()> {

	// [Boot] [Telemetry] Bring up shared OTLP telemetry.
	// No-op in release builds and when `Capture=false`. This is the single
	// canonical telemetry init for BOTH binaries: `Download` calls `Fn`
	// directly, and `SideCar`'s main delegates to `Fn` too. Do not add a
	// second call in main.rs - Common's Initialize.rs is not idempotent
	// (it discards the `OnceLock::set` result at :25 and still reaches
	// CaptureSession at :47), so a second call emits a duplicate session
	// event. Tier::SideCar is the correct context for both entry points.
	Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::Enum::SideCar)
		.await;

	Logger();

	info!("Starting Universal Sidecar vendoring process...");

	// --- Setup ---
	let BaseSidecarDirectory = GetBaseSidecarDirectory()?;

	// Manage the .gitattributes file for Git LFS.
	UpdateGitattributes(&BaseSidecarDirectory)?;

	// Define and create the dedicated directory for temporary downloads.
	let TempDownloadsDirectory = BaseSidecarDirectory.join("Temporary");

	fs::create_dir_all(&TempDownloadsDirectory).with_context(|| {
		format!(
			"Failed to create temporary directory at {:?}",

			TempDownloadsDirectory
		)
	})?;

	let CachePath = BaseSidecarDirectory.join("Cache.json");

	let Cache = Arc::new(Mutex::new(DownloadCache::Load(&CachePath)));

	// Defensive: a zero duration would disable the bound and reintroduce the
	// indefinite hang this change removes. Warn and fail loudly rather than
	// start an unbounded vendoring run or silently report success on a stall.
	if RequestTimeout.as_secs() == 0 || ConnectTimeout.as_secs() == 0 {
		warn!(
			"Vendoring HTTP timeout configuration is invalid (zero duration); \
			 refusing to start unbounded downloads."
		);

		return Err(anyhow!(
			"Invalid vendoring HTTP timeout configuration: zero duration."
		));
	}

	// Build the shared client with explicit bounds. reqwest defaults every
	// timeout to `None`, so without these a peer that stops answering the
	// chunk stream in `DownloadFile` can hang the pipeline forever. The same
	// client backs the version-index fetch and every archive download.
	let HTTPClient = Client::builder()
		.timeout(RequestTimeout)
		.connect_timeout(ConnectTimeout)
		.build()
		.with_context(
			|| "Failed to build the vendoring HTTP client with timeouts.",
		)?;

	let PlatformMatrix = GetPlatformMatrix();

	let SidecarsToFetch = GetSidecarsToFetch();

	// Fetch Node versions once to be used by all tasks.
	let NodeVersions = FetchNodeVersions(&HTTPClient).await?;

	let mut TasksToRun = Vec::new();

	// --- Task Generation Phase (Sequential) ---
	// First, we determine which downloads are necessary by checking the cache.
	for Platform in &PlatformMatrix {
		info!(
			"--- Processing architecture: '{}' ---",

			Platform.TauriTargetTriple
		);

		for (SidecarName, MajorVersions) in &SidecarsToFetch {
			info!("  -> Processing sidecar: '{}'", SidecarName);

			for MajorVersion in MajorVersions {
				let DestinationDirectory = BaseSidecarDirectory
					.join(&Platform.TauriTargetTriple)
					.join(SidecarName)
					.join(MajorVersion);

				// --- Sidecar-Specific Download Logic ---
				if SidecarName == "NODE" {
					let FullVersion = match ResolveLatestPatchVersion(
						MajorVersion,

						&NodeVersions,
					) {
						Some(Version) => Version,

						None => {
							warn!(
								"      Could not resolve a specific version \
								 for Node.js v{}. Skipping.",
								MajorVersion
							);

							continue;
						},
					};

					// Check cache to see if we need to download/update.
					let CacheKey = format!(
						"{}/{}/{}",

						&Platform.TauriTargetTriple, SidecarName, MajorVersion
					);

					let CachedVersion = match Cache.lock() {
						Ok(Guard) => Guard.Entries.get(&CacheKey).cloned(),

						Err(Poisoned) => {
							warn!(
								"      Cache mutex poisoned while reading the \
								 cached version for '{}'; recovering cache \
								 data instead of panicking.",
								CacheKey
							);

							Poisoned
								.into_inner()
								.Entries
								.get(&CacheKey)
								.cloned()
						},
					};

					if Some(FullVersion.clone()) == CachedVersion {
						info!(
							"    v{} ({}) is already up to date, skipping.",

							MajorVersion, FullVersion
						);

						continue;
					}

					if CachedVersion.is_some() {
						info!(
							"    Found newer patch for v{}: {} -> {}. \
							 Scheduling update.",
							MajorVersion,

							CachedVersion.unwrap(),

							FullVersion
						);
					} else {
						info!(
							"    Processing v{} (resolved to {})...",

							MajorVersion, FullVersion
						);
					}

					let ArchiveExtension = &Platform.ArchiveExtension;

					let ArchiveName = format!(
						"node-{}-{}.{}",

						FullVersion,

						Platform.DownloadIdentifier,

						ArchiveExtension
					);

					let DownloadURL = format!(
						"https://nodejs.org/dist/{}/{}",

						FullVersion, ArchiveName
					);

					let ExtractedFolderName = format!(
						"node-{}-{}",

						FullVersion, Platform.DownloadIdentifier
					);

					let Task = DownloadTask {
						ArchiveType:if ArchiveExtension == "zip" {
							ArchiveType::Zip
						} else {
							ArchiveType::TarGz
						},

						DestinationDirectory,

						DownloadURL,

						ExtractedFolderName,

						FullVersion,

						MajorVersion:MajorVersion.clone(),

						SidecarName:SidecarName.clone(),

						TauriTargetTriple:Platform.TauriTargetTriple.clone(),

						TempParentDirectory:TempDownloadsDirectory.clone(),
					};

					TasksToRun.push(Task);
				}

				// To add Deno, you would add an `else if SidecarName == "DENO"`
				// block here.
			}
		}
	}

	// --- Concurrent Execution Phase ---
	if TasksToRun.is_empty() {
		info!("All sidecar binaries are already up to date.");
	} else {
		info!(
			"Found {} tasks to run. Starting concurrent downloads...",

			TasksToRun.len()
		);

		// Limit to 8 concurrent jobs or num CPUs, whichever is smaller.
		let NumberOfConcurrentJobs = num_cpus::get().min(8);

		// Spawn a Tokio task for each download.
		// Run tasks concurrently.
		let Results = stream::iter(TasksToRun)
			.map(|Task| {
				let Client = HTTPClient.clone();

				let Cache = Arc::clone(&Cache);

				tokio::spawn(async move {
					ProcessDownloadTask(Task, Client, Cache).await
				})
			})
			.buffer_unordered(NumberOfConcurrentJobs)
			.collect::<Vec<_>>()
			.await;

		// Check for any errors that occurred during the concurrent tasks.
		// A joined task is Result<anyhow::Result<()>, JoinError>: the outer
		// error is a spawn-time panic/cancellation, the inner error is a
		// per-file failure already reported by `ProcessDownloadTask`.
		// Capture the expected count before consuming `Results` so the
		// failure message can name both how many tasks failed and how many
		// were attempted (a missing/zero count can never read as success).
		let TotalTasks = Results.len();

		let mut ErrorsEncountered:usize = 0;

		for TaskResult in Results {
			match TaskResult {
				// The spawned task never produced a result: it was cancelled
				// or panicked. Both are failures - never fold either into a
				// successful run, whatever the inner pipeline reported.
				Err(JoinError) if JoinError.is_cancelled() => {
					warn!("A download task was cancelled: {}", JoinError);

					ErrorsEncountered += 1;
				},

				Err(JoinError) => {
					error!("A download task panicked: {}", JoinError);

					ErrorsEncountered += 1;
				},

				// The task ran but reported a failure. Its detail is already
				// logged inside `ProcessDownloadTask`; re-log here so it is
				// visible at the pipeline boundary too, then count it.
				Ok(Err(AppError)) => {
					error!("A download task failed: {}", AppError);

					ErrorsEncountered += 1;
				},

				// A genuinely successful task adds nothing to the error count
				// and leaves the success path untouched.
				Ok(Ok(())) => {},
			}
		}

		if ErrorsEncountered > 0 {
			error!(
				"Completed with {} of {} download task(s) in error; aborting \
				 vendoring before finalization.",
				ErrorsEncountered, TotalTasks
			);

			// Propagate the aggregate failure to both entry points - the
			// standalone `main` below and the binary `main` in main.rs both
			// turn an Err from `Fn` into a non-zero exit status. Individual
			// task errors above stay logged; this names the failing operation
			// (vendoring download) and its count at the pipeline boundary.
			return Err(anyhow!(
				"Sidecar vendoring download failed: {} of {} download task(s) \
				 failed (panic, cancellation, or per-file error); no usable \
				 sidecar set can be guaranteed",
				ErrorsEncountered,

				TotalTasks
			));
		}
	}

	// --- Finalization ---
	info!("Saving updated cache...");

	match Cache.lock() {
		Ok(Guard) => Guard.Save(&CachePath)?,

		Err(Poisoned) => {
			warn!(
				"Cache mutex poisoned while saving the download cache; \
				 recovering cache data to avoid a panic and retrying the save."
			);

			Poisoned.into_inner().Save(&CachePath)?
		},
	};

	info!(
		"All sidecar binaries have been successfully processed and organized."
	);

	Ok(())
}

// --- Imports ---
use std::{
	collections::HashMap,
	env,
	fs::{self, File},
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;

use anyhow::{Context, Result, anyhow};

use colored::*;

use futures::stream::{self, StreamExt};

use log::{LevelFilter, error, info, warn};

use reqwest::Client;

use serde::{Deserialize, Serialize};

use tempfile::Builder;

use toml;

#[cfg(test)]
mod Tests {
	use super::{
		DownloadCache,
		FindBaseSidecarDirectory,
		GetPlatformMatrix,
		GetSidecarsToFetch,
		NodeVersionInfo,
		ParseChecksum,
		ResolveLatestPatchVersion,
		Sha256File,
		UpdateGitattributes,
	};

	#[test]
	fn the_platform_matrix_names_every_target() {
		let Matrix = GetPlatformMatrix();

		assert_eq!(Matrix.len(), 5);

		let Mac = Matrix
			.iter()
			.find(|Each| Each.DownloadIdentifier == "darwin-arm64")
			.expect("darwin-arm64 row");

		assert_eq!(Mac.ArchiveExtension, "tar.gz");

		assert_eq!(Mac.TauriTargetTriple, "aarch64-apple-darwin");

		let Windows = Matrix
			.iter()
			.find(|Each| Each.DownloadIdentifier == "win-x64")
			.expect("win-x64 row");

		assert_eq!(Windows.ArchiveExtension, "zip");

		assert_eq!(Windows.TauriTargetTriple, "x86_64-pc-windows-msvc");
	}

	#[test]
	fn the_sidecar_list_names_node_majors() {
		let Sidecars = GetSidecarsToFetch();

		let Majors = Sidecars.get("NODE").expect("the NODE sidecar");

		assert_eq!(Majors.first().map(String::as_str), Some("24"));

		assert!(Majors.contains(&String::from("22")));

		assert!(Majors.contains(&String::from("16")));
	}

	#[test]
	fn resolve_latest_patch_version_picks_the_major() {
		let Versions = vec![
			NodeVersionInfo { version:String::from("v24.1.0") },

			NodeVersionInfo { version:String::from("v22.3.1") },

			NodeVersionInfo { version:String::from("v22.2.0") },
		];

		assert_eq!(
			ResolveLatestPatchVersion("22", &Versions).as_deref(),

			Some("v22.3.1")
		);

		assert_eq!(ResolveLatestPatchVersion("20", &Versions), None);

		// The dot after the major keeps `2` from matching `v22.3.1`.
		assert_eq!(ResolveLatestPatchVersion("2", &Versions), None);
	}

	#[test]
	fn update_gitattributes_creates_and_is_idempotent() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		UpdateGitattributes(Dir.path()).expect("the file is created");

		let Path = Dir.path().join(".gitattributes");

		let First = std::fs::read_to_string(&Path).expect("the file is read");

		assert!(First.contains(
			"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text"
		));

		assert!(First.contains(
			"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text"
		));

		assert!(First.contains(
			"Target/debug/SideCarServe filter=lfs diff=lfs merge=lfs -text"
		));

		UpdateGitattributes(Dir.path()).expect("the second run succeeds");

		let Second =
			std::fs::read_to_string(&Path).expect("the file is read again");

		assert_eq!(First, Second, "a second run adds nothing");
	}

	#[test]
	fn update_gitattributes_appends_only_the_missing_rules() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		let Path = Dir.path().join(".gitattributes");

		std::fs::write(
			&Path,

			"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text\n",
		)
		.expect("the partial file is written");

		UpdateGitattributes(Dir.path()).expect("missing rules are appended");

		let Text = std::fs::read_to_string(&Path).expect("the file is read");

		assert_eq!(
			Text.matches(
				"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text"
			)
			.count(),

			1,

			"an existing rule is not duplicated"
		);

		assert!(Text.contains(
			"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text"
		));
	}

	#[test]
	fn find_base_sidecar_directory_recognizes_crate_and_workspace_layouts() {
		// Layout A: Configuration/Source/Library.rs directly in the crate.
		let Crate = tempfile::tempdir().expect("a temporary directory");

		std::fs::create_dir_all(Crate.path().join("Configuration/Source"))
			.expect("the source directory exists");

		std::fs::write(
			Crate.path().join("Configuration/Source/Library.rs"),

			b"",
		)
		.expect("Library.rs is written");

		let Deep = Crate.path().join("Target/debug");

		std::fs::create_dir_all(&Deep).expect("the build directory exists");

		assert_eq!(
			FindBaseSidecarDirectory(&Deep),

			Some(Crate.path().to_path_buf())
		);

		// Layout B: Cargo.toml names SideCar beside Configuration/Source.
		let ManifestCrate = tempfile::tempdir().expect("a temporary directory");

		std::fs::create_dir_all(
			ManifestCrate.path().join("Configuration/Source"),
		)
		.expect("the source directory exists");

		std::fs::write(
			ManifestCrate.path().join("Cargo.toml"),

			"[package]\nname = \"SideCar\"\n",
		)
		.expect("Cargo.toml is written");

		let Nested = ManifestCrate.path().join("Nested/Deep");

		std::fs::create_dir_all(&Nested).expect("the nested directory exists");

		assert_eq!(
			FindBaseSidecarDirectory(&Nested),

			Some(ManifestCrate.path().to_path_buf())
		);

		// Layout C: Element/SideCar/Cargo.toml under the workspace root.
		let Workspace = tempfile::tempdir().expect("a temporary directory");

		let Element = Workspace.path().join("Element/SideCar");

		std::fs::create_dir_all(Element.join("Configuration/Source"))
			.expect("the element source directory exists");

		std::fs::write(
			Element.join("Cargo.toml"),

			"[package]\nname = \"SideCar\"\n",
		)
		.expect("the element manifest is written");

		let WorkspaceDeep = Workspace.path().join("Target/debug");

		std::fs::create_dir_all(&WorkspaceDeep)
			.expect("the workspace build directory exists");

		assert_eq!(FindBaseSidecarDirectory(&WorkspaceDeep), Some(Element));

		// No marker anywhere above the start: refused.
		let Empty = tempfile::tempdir().expect("a temporary directory");

		assert_eq!(FindBaseSidecarDirectory(Empty.path()), None);
	}

	#[test]
	fn cache_round_trips_sorted_and_recovers_from_malformed_files() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		let CachePath = Dir.path().join("Cache.json");

		let Missing = DownloadCache::Load(&CachePath);

		assert!(Missing.Entries.is_empty());

		let mut Cache = DownloadCache::default();

		Cache.Entries.insert(
			"aarch64-apple-darwin/NODE/24".to_string(),

			"v24.1.0".to_string(),
		);

		Cache.Entries.insert(
			"x86_64-unknown-linux-gnu/NODE/22".to_string(),

			"v22.3.1".to_string(),
		);

		Cache.Save(&CachePath).expect("the cache is saved");

		let Text =
			std::fs::read_to_string(&CachePath).expect("the cache is read");

		let First =
			Text.find("aarch64-apple-darwin/NODE/24").expect("first key");

		let Second =
			Text.find("x86_64-unknown-linux-gnu/NODE/22").expect("second key");

		assert!(First < Second, "entries are sorted by key: {Text}");

		assert!(
			Text.bytes().any(|Byte| Byte == 9),

			"the cache is tab-indented: {Text}"
		);

		let Loaded = DownloadCache::Load(&CachePath);

		assert_eq!(
			Loaded
				.Entries
				.get("aarch64-apple-darwin/NODE/24")
				.map(String::as_str),

			Some("v24.1.0")
		);

		assert_eq!(
			Loaded
				.Entries
				.get("x86_64-unknown-linux-gnu/NODE/22")
				.map(String::as_str),

			Some("v22.3.1")
		);

		std::fs::write(&CachePath, b"{ not json")
			.expect("bad cache is written");

		let Malformed = DownloadCache::Load(&CachePath);

		assert!(Malformed.Entries.is_empty());
	}

	#[test]
	fn parse_checksum_selects_the_named_file_case_insensitively() {
		let Text = "\
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  node-v24.0.0-darwin-arm64.tar.gz
ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  node-v24.0.0-linux-x64.tar.gz
";

		assert_eq!(
			ParseChecksum(Text, "node-v24.0.0-darwin-arm64.tar.gz").as_deref(),

			Some(
				"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
			)
		);

		assert_eq!(
			ParseChecksum(Text, "node-v24.0.0-linux-x64.tar.gz").as_deref(),

			Some(
				"abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
			)
		);

		assert_eq!(ParseChecksum(Text, "node-v24.0.0-win-x64.zip"), None);
	}

	#[test]
	fn sha256_file_hashes_known_bytes() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		let Path = Dir.path().join("abc.bin");

		std::fs::write(&Path, b"abc").expect("the file is written");

		assert_eq!(
			Sha256File(&Path).expect("the file is hashed"),

			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		);

		assert!(Sha256File(&Dir.path().join("missing")).is_err());
	}
}
