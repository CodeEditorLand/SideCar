//! # Download::Tests::Cache::CacheRoundTripsSortedAndRecoversFromMalformedFiles: the cache round-trips and recovers

#[test]
fn Fn() {
	let Dir = tempfile::tempdir().expect("a temporary directory");

	let CachePath = Dir.path().join("Cache.json");

	assert!(
		DownloadCache::TasksDownloadCache::Load(&CachePath).Entries.is_empty()
	);

	let mut Cache = DownloadCache::TasksDownloadCache::default();

	Cache.Entries.insert(
		"x86_64-unknown-linux-gnu/NODE/22".to_string(),
		"v22.3.1".to_string(),
	);

	// Inserted after the later-sorting key: the ordered cache still saves
	// alphabetically.
	Cache.Entries.insert(
		"aarch64-apple-darwin/NODE/24".to_string(),
		"v24.1.0".to_string(),
	);

	Cache.Save(&CachePath).expect("the cache is saved");

	let Text = std::fs::read_to_string(&CachePath).expect("the cache is read");

	assert!(
		Text.find("aarch64-apple-darwin/NODE/24").expect("first key")
			< Text
				.find("x86_64-unknown-linux-gnu/NODE/22")
				.expect("second key"),
		"entries are sorted by key: {Text}"
	);

	assert!(
		Text.bytes().any(|Byte| Byte == 9),
		"the cache is tab-indented: {Text}"
	);

	let Loaded = DownloadCache::TasksDownloadCache::Load(&CachePath);

	assert_eq!(
		Loaded.Entries.get("aarch64-apple-darwin/NODE/24").map(String::as_str),
		Some("v24.1.0")
	);

	assert_eq!(
		Loaded
			.Entries
			.get("x86_64-unknown-linux-gnu/NODE/22")
			.map(String::as_str),
		Some("v22.3.1")
	);

	std::fs::write(&CachePath, b"{ not json").expect("bad cache is written");

	assert!(
		DownloadCache::TasksDownloadCache::Load(&CachePath).Entries.is_empty()
	);
}

use super::super::super::Support::Tasks::DownloadCache;
