//! # Download::Support::Tasks::ProcessDownloadTask: download, extract, install and cache one task
//!
//! ## Contract
//!
//! - `Fn(<Task>, <Client>, <Cache>) -> Result<()>`: creates a temp directory,
//!   downloads, extracts, installs into the destination and records the
//!   resolved version in the cache.
//!
//! ## Limits
//!
//! - A poisoned cache mutex is recovered with a warning rather than a panic; a
//!   missing extracted folder is an error.

/// Processes a single download task: downloads, extracts, installs, and caches.
///
/// Designed to run concurrently for multiple tasks via Tokio tasks.
pub(in super::super::super) async fn Fn(
	Task:DownloadTask::TasksDownloadTask,

	Client:Client,

	Cache:Arc<Mutex<DownloadCache::TasksDownloadCache>>,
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

	match DownloadFile::Fn(&Client, &Task.DownloadURL, &ArchivePath).await {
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

	match ExtractArchive::Fn(
		&Task.ArchiveType,

		&ArchivePath,

		TempDirectory.path(),
	) {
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

use std::{
	fs,
	sync::{Arc, Mutex},
};

use anyhow::{Context, Result, anyhow};

use log::{error, info, warn};

use reqwest::Client;

use tempfile::Builder;

use super::{
	super::Network::DownloadFile,
	DownloadCache,
	DownloadTask,
	ExtractArchive,
};
