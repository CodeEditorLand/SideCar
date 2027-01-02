//! # LibrarySideCar::Download: universal sidecar vendor
//!
//! ## Contract
//!
//! - `Fn() -> Result<()>`: initialises telemetry once (`Tier::SideCar`), sets
//!   the logger (`Logger::Fn`), resolves the base directory
//!   (`GetBaseSidecarDirectory::Fn`), updates `.gitattributes`
//!   (`UpdateGitattributes::Fn`), loads `Cache.json`
//!   (`DownloadCache::TasksDownloadCache`), fetches the Node.js index
//!   (`FetchNodeVersions::Fn`), and concurrently downloads, extracts and
//!   installs every missing or outdated `NODE` major (16 through 24) for the
//!   five platform triples into `<Triple>/<SidecarName>/<MajorVersion>`, then
//!   saves the cache.
//! - A cache entry whose version equals the resolved latest patch skips its
//!   task only while the destination directory exists; a cached-but-missing
//!   install is scheduled again.
//! - `MUST` use the shared HTTP client with `RequestTimeout::Const` (600 s) and
//!   `ConnectTimeout::Const` (30 s); a zero duration is refused before any
//!   download.
//! - `MUST` fail a stream that ends before its advertised `Content-Length`
//!   (mechanism: byte-count check in `DownloadFile::Fn`).
//! - `MUST` verify each download against the sibling `SHASUMS256.txt` when that
//!   file is published beside it (Node.js dist): a missing entry or a digest
//!   mismatch is an error, and a mismatched file is removed; only a `404` for a
//!   host without a `SHASUMS256.txt` skips verification with a warning, and any
//!   other checksum-list fetch or status failure refuses the download
//!   (`VerifyChecksum::Fn`).
//! - Refuses any failed, cancelled or panicked task with one aggregate `anyhow`
//!   error naming the failing count (mechanism: `Result` from `Fn`).
//! - Refuses a missing extracted folder and an unresolvable major version (the
//!   latter is skipped with a warning) (mechanism: `Result` / `match`).
//! - `Logger::Fn` reads `RUST_LOG` (`LogEnvironmentVariable::Const`) and
//!   defaults to `info`.
//!
//! ## Limits
//!
//! - Extraction failures and partial downloads propagate as `anyhow` errors.
//! - Only the `NODE` sidecar and the five platform rows in
//!   `GetPlatformMatrix::Fn` (triples from `Hosted::Platform::Target::Triple`)
//!   are vendored.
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

mod Support;

pub mod ConnectTimeout;

pub mod Logger;

pub mod LogEnvironmentVariable;

pub mod RequestTimeout;

#[cfg(test)]
mod Tests;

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
	Common::Telemetry::Initialize::Fn(
		Common::Telemetry::Tier::TelemetryTier::SideCar,
	)
	.await;

	Logger::Fn();

	info!("Starting Universal Sidecar vendoring process...");

	// --- Setup ---
	let BaseSidecarDirectory = Support::Layout::GetBaseSidecarDirectory::Fn()?;

	// Manage the .gitattributes file for Git LFS.
	Support::Layout::UpdateGitattributes::Fn(&BaseSidecarDirectory)?;

	// Define and create the dedicated directory for temporary downloads.
	let TempDownloadsDirectory = BaseSidecarDirectory.join("Temporary");

	fs::create_dir_all(&TempDownloadsDirectory).with_context(|| {
		format!(
			"Failed to create temporary directory at {:?}",
			TempDownloadsDirectory
		)
	})?;

	let CachePath = BaseSidecarDirectory.join("Cache.json");

	let Cache = Arc::new(Mutex::new(
		Support::Tasks::DownloadCache::TasksDownloadCache::Load(&CachePath),
	));

	// Defensive: a zero duration would disable the bound and reintroduce the
	// indefinite hang this change removes. Warn and fail loudly rather than
	// start an unbounded vendoring run or silently report success on a stall.
	if RequestTimeout::Const.as_secs() == 0
		|| ConnectTimeout::Const.as_secs() == 0
	{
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
	// chunk stream in `DownloadFile::Fn` can hang the pipeline forever. The
	// same client backs the version-index fetch and every archive download.
	let HTTPClient = Client::builder()
		.timeout(RequestTimeout::Const)
		.connect_timeout(ConnectTimeout::Const)
		.build()
		.with_context(
			|| "Failed to build the vendoring HTTP client with timeouts.",
		)?;

	let PlatformMatrix = Support::Layout::GetPlatformMatrix::Fn();

	let SidecarsToFetch = Support::Layout::GetSidecarsToFetch::Fn();

	// Fetch Node versions once to be used by all tasks.
	let NodeVersions =
		Support::Network::FetchNodeVersions::Fn(&HTTPClient).await?;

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
					let FullVersion =
						match Support::Network::ResolveLatestPatchVersion::Fn(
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

					if Some(FullVersion.clone()) == CachedVersion
						&& DestinationDirectory.is_dir()
					{
						info!(
							"    v{} ({}) is already up to date, skipping.",
							MajorVersion, FullVersion
						);

						continue;
					}

					match &CachedVersion {
						Some(Cached) if *Cached != FullVersion => {
							info!(
								"    Found newer patch for v{}: {} -> {}. \
								 Scheduling update.",
								MajorVersion, Cached, FullVersion
							);
						},

						Some(_) => {
							warn!(
								"    Cache lists v{} ({}) as installed, but \
								 {} is missing; scheduling a fresh download.",
								MajorVersion,
								FullVersion,
								DestinationDirectory.display()
							);
						},

						None => {
							info!(
								"    Processing v{} (resolved to {})...",
								MajorVersion, FullVersion
							);
						},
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

					TasksToRun.push(
						Support::Tasks::DownloadTask::TasksDownloadTask {
							ArchiveType: if ArchiveExtension == "zip" {
								Support::Tasks::ArchiveType::TasksArchiveType::Zip
							} else {
								Support::Tasks::ArchiveType::TasksArchiveType::TarGz
							},

							DestinationDirectory,

							DownloadURL,

							ExtractedFolderName,

							FullVersion,

							MajorVersion: MajorVersion.clone(),

							SidecarName: SidecarName.clone(),

							TauriTargetTriple: Platform
								.TauriTargetTriple
								.clone(),

							TempParentDirectory: TempDownloadsDirectory.clone(),
						},
					);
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
					Support::Tasks::ProcessDownloadTask::Fn(Task, Client, Cache)
						.await
				})
			})
			.buffer_unordered(NumberOfConcurrentJobs)
			.collect::<Vec<_>>()
			.await;

		// Check for any errors that occurred during the concurrent tasks.
		// A joined task is Result<anyhow::Result<()>, JoinError>: the outer
		// error is a spawn-time panic/cancellation, the inner error is a
		// per-file failure already reported by `ProcessDownloadTask::Fn`.
		// Capture the expected count before consuming `Results` so the
		// failure message can name both how many tasks failed and how many
		// were attempted (a missing/zero count can never read as success).
		let TotalTasks = Results.len();

		let mut ErrorsEncountered: usize = 0;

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
				// logged inside `ProcessDownloadTask::Fn`; re-log here so it is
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

use std::{
	fs,
	sync::{Arc, Mutex},
};

use anyhow::{Context, Result, anyhow};
use futures::stream::{self, StreamExt};
use log::{error, info, warn};
use reqwest::Client;
