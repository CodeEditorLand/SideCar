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
//! - Only a `404 Not Found` response for the sibling `SHASUMS256.txt` is
//!   treated as "this host publishes no checksums" and skips verification with
//!   a warning. A network failure or any other non-success status refuses the
//!   download instead of silently accepting an unverified file.

/// Verifies a downloaded file against the SHA-256 listed in the sibling
/// `SHASUMS256.txt` published beside it.
///
/// Returns `Ok(())` without verifying only when the sibling file is absent
/// with `404 Not Found` (a host that publishes no checksums); refuses a
/// checksum-list fetch failure, any other non-success status, a missing entry
/// or a digest mismatch, removing the mismatched file first.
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
			return Err(Error).with_context(|| {
				format!(
					"Failed to fetch checksum list {}; refusing to install \
					 an unverified download of {}",
					ShasumsURL, FileName
				)
			});
		},
	};

	if !Response.status().is_success() {
		let Status = Response.status();

		if ShouldSkipVerification(Status) {
			warn!(
				"      Checksum list {} is not published (404); skipping \
				 verification.",
				ShasumsURL
			);

			return Ok(());
		}

		return Err(anyhow!(
			"Checksum list {} returned {}; refusing to install an \
			 unverified download of {}",
			ShasumsURL,

			Status,

			FileName
		));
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

/// Only an absent checksum list (`404 Not Found`) means the host publishes no
/// checksums; every other non-success status must refuse the download.
fn ShouldSkipVerification(Status:reqwest::StatusCode) -> bool {

	Status == reqwest::StatusCode::NOT_FOUND
}

#[cfg(test)]
mod Test {
	use super::ShouldSkipVerification;

	#[test]
	fn only_not_found_skips_verification() {
		assert!(ShouldSkipVerification(reqwest::StatusCode::NOT_FOUND));

		for Status in [
			reqwest::StatusCode::INTERNAL_SERVER_ERROR,

			reqwest::StatusCode::BAD_GATEWAY,

			reqwest::StatusCode::SERVICE_UNAVAILABLE,

			reqwest::StatusCode::FORBIDDEN,

			reqwest::StatusCode::UNAUTHORIZED,
		] {
			assert!(
				!ShouldSkipVerification(Status),

				"{} must refuse the download",

				Status
			);
		}
	}
}
