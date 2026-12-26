//! # Download::Support::Network::VerifyChecksum: verify a download against `SHASUMS256.txt`
//!
//! ## Contract
//!
//! - `Fn(<Client>, <URL>, <DestinationPath>) -> Result<()>`: fetches the
//!   sibling `SHASUMS256.txt`, parses the entry for the archive and compares it
//!   with `SHA256File::Fn`; a missing entry or mismatch is an error and a
//!   mismatched file is removed.
//!
//! ## Limits
//!
//! - A host with no `SHASUMS256.txt` skips verification with a warning.

/// Verifies a downloaded file against the SHA-256 listed in the sibling
/// `SHASUMS256.txt` published beside it.
///
/// Returns `Ok(())` without verifying when the sibling file is not available
/// (a host that publishes no checksums); refuses a missing entry or a digest
/// mismatch, removing the mismatched file first.
pub(in super::super::super) async fn Fn(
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

	let Expected = ParseChecksum::Fn(&Text, FileName).ok_or_else(|| {
		anyhow!("No checksum entry for {} in {}", FileName, ShasumsURL)
	})?;

	let Actual = SHA256File::Fn(DestinationPath)?;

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

use std::path::Path;

use anyhow::{Context, Result, anyhow};

use log::{info, warn};

use reqwest::Client;

use super::{ParseChecksum, SHA256File};
