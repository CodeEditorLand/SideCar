//! # Download::Support::Tasks::ExtractArchive: unpack a downloaded archive
//!
//! ## Contract
//!
//! - `Fn(<ArchiveType>, <ArchivePath>, <ExtractionDirectory>) -> Result<()>`:
//!   fully extracts a ZIP or tar.gz archive into `ExtractionDirectory`.
//!
//! ## Limits
//!
//! - No partial-extraction recovery; a corrupt archive propagates the archive
//!   error.

/// Extracts a downloaded archive into a target directory.
///
/// Performs a full extraction of zip or tar.gz archives to ensure a complete
/// distribution.
pub(in super::super::super) fn Fn(
	ArchiveType: &ArchiveType::TasksArchiveType,

	ArchivePath: &Path,

	ExtractionDirectory: &Path,
) -> Result<()> {
	info!("Performing a full extraction of the archive...");

	match ArchiveType {
		ArchiveType::TasksArchiveType::Zip => {
			let mut Archive = zip::ZipArchive::new(File::open(ArchivePath)?)?;

			Archive.extract(ExtractionDirectory)?;
		},

		ArchiveType::TasksArchiveType::TarGz => {
			let mut Archive = tar::Archive::new(flate2::read::GzDecoder::new(
				File::open(ArchivePath)?,
			));

			Archive.unpack(ExtractionDirectory)?;
		},
	}

	Ok(())
}

use std::{fs::File, path::Path};

use anyhow::Result;
use log::info;

use super::ArchiveType;
