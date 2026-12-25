//! # Download::Tests::Integrity: checksum parsing and file hashing tests

/// The digest lookup is case-insensitive.
mod ParseChecksumSelectsTheNamedFileCaseInsensitively;

/// The file hash matches the known digest.
mod SHA256FileHashesKnownBytes;
