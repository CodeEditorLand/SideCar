//! # Download::Tests::Cache::CacheRejectsForeignSchemaAndInvalidEntries: the cache rejects foreign schema, malformed entries and invalid saves

/// The cache rejects foreign schema, malformed entries and invalid saves.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().expect("a temporary directory");

	let CachePath = Dir.path().join("Cache.json");

	let Load_Text = |Text: &str| -> DownloadCache::TasksDownloadCache {
		std::fs::write(&CachePath, Text).expect("the cache fixture is written");

		DownloadCache::TasksDownloadCache::Load(&CachePath)
	};

	assert!(
		Load_Text(
			r#"{"Entries":{"x86_64-pc-windows-msvc/NODE/24":"v24.24.0"},"Extra":1}"#
		)
		.Entries
		.is_empty(),
		"an unknown top-level field is refused"
	);

	assert!(
		Load_Text(r#"{}"#).Entries.is_empty(),
		"a missing Entries field is refused"
	);

	assert!(
		Load_Text(r#"{"Entries":{"x86_64-pc-windows-msvc/NODE/24":24}}"#)
			.Entries
			.is_empty(),
		"a non-string version is refused"
	);

	assert!(
		Load_Text(r#"{"Entries":{"not-a-composite-key":"v24.24.0"}}"#)
			.Entries
			.is_empty(),
		"a key without three segments is refused"
	);

	assert!(
		Load_Text(r#"{"Entries":{"x86_64-pc-windows-msvc/NODE/":"v24.24.0"}}"#)
			.Entries
			.is_empty(),
		"a key with an empty segment is refused"
	);

	assert!(
		Load_Text(r#"{"Entries":{"x86_64-pc-windows-msvc/NODE/24":""}}"#)
			.Entries
			.is_empty(),
		"an empty version is refused"
	);

	let Valid = Load_Text(
		r#"{"Entries":{"x86_64-pc-windows-msvc/NODE/24":"v24.24.0"}}"#,
	);

	assert_eq!(
		Valid.Entries.get("x86_64-pc-windows-msvc/NODE/24").map(String::as_str),
		Some("v24.24.0"),
		"a valid cache still loads"
	);

	let mut Invalid = DownloadCache::TasksDownloadCache::default();

	Invalid
		.Entries
		.insert("not-a-composite-key".to_string(), "v24.24.0".to_string());

	assert!(
		Invalid.Save(&CachePath).is_err(),
		"an invalid cache is refused by Save"
	);

	assert!(
		std::fs::read_to_string(&CachePath)
			.expect("the cache is read")
			.contains("x86_64-pc-windows-msvc/NODE/24"),
		"a refused save leaves the previous cache untouched"
	);

	let Checked_In =
		std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cache.json");

	assert!(
		!DownloadCache::TasksDownloadCache::Load(&Checked_In)
			.Entries
			.is_empty(),
		"the checked-in Cache.json still validates"
	);
}

use super::super::super::Support::Tasks::DownloadCache;
