//! # Download::Tests::Catalog::ResolveLatestPatchVersionPicksTheMajor: the resolver picks the latest patch of a major

#[test]
fn Fn() {
	let Versions = vec![
		NodeVersionInfo::NetworkNodeVersionInfo {
			version: String::from("v24.1.0"),
		},
		NodeVersionInfo::NetworkNodeVersionInfo {
			version: String::from("v22.3.1"),
		},
		NodeVersionInfo::NetworkNodeVersionInfo {
			version: String::from("v22.2.0"),
		},
	];

	assert_eq!(
		ResolveLatestPatchVersion::Fn("22", &Versions).as_deref(),
		Some("v22.3.1")
	);

	assert_eq!(ResolveLatestPatchVersion::Fn("20", &Versions), None);

	// The dot after the major keeps `2` from matching `v22.3.1`.
	assert_eq!(ResolveLatestPatchVersion::Fn("2", &Versions), None);
}

use super::super::super::Support::Network::{
	NodeVersionInfo,
	ResolveLatestPatchVersion,
};
