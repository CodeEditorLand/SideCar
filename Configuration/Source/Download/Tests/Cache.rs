//! # Download::Tests::Cache: cache round-trip and recovery tests

/// The cache rejects foreign schema, malformed entries and invalid saves.
mod CacheRejectsForeignSchemaAndInvalidEntries;

/// The cache round-trips and recovers from malformed files.
mod CacheRoundTripsSortedAndRecoversFromMalformedFiles;
