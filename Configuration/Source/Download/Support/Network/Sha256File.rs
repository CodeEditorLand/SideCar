//! # Download::Support::Network::Sha256File: hash a file with SHA-256
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String>`: lower-case hex SHA-256 of the file at
//!   `Path`, streamed in 64 KiB chunks.
//!
//! ## Limits
//!
//! - An unreadable file propagates as an `anyhow` error.

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result};

/// Lower-case hex SHA-256 of the file at `Path`.
pub(in super::super::super) fn Fn(Path:&Path) -> Result<String> {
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
