//! # Download::Support::Network::DownloadFile: stream a download and verify it
//!
//! ## Contract
//!
//! - `Fn(<Client>, <URL>, <DestinationPath>) -> Result<()>`: streams the body
//!   to the destination, fails a stream shorter than its advertised
//!   `Content-Length`, and verifies the file through `VerifyChecksum::Fn`.
//!
//! ## Limits
//!
//! - A timeout or read error propagates as an `anyhow` error; no retry.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use log::warn;
use reqwest::Client;

use super::VerifyChecksum;

/// Downloads a file from a URL to a specified path.
///
/// The supplied client carries explicit total-request and connect timeouts,
/// so a stalled peer surfaces as a `reqwest` timeout error rather than hanging
/// the caller forever. Any error here is returned to `ProcessDownloadTask::Fn`,
/// which reports it and lets `Fn` fail the whole pipeline (non-zero exit).
pub(in super::super::super) async fn Fn(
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

	VerifyChecksum::Fn(Client, URL, DestinationPath).await?;

	Ok(())
}
