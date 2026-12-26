//! # Run::Tests::VersionKeyOrdersMajorsNumerically: numeric prefixes sort numerically

#[test]
fn Fn() {

	assert!(VersionKey::Fn("24") > VersionKey::Fn("9"));

	assert!(VersionKey::Fn("v10") > VersionKey::Fn("v9"));

	assert!(VersionKey::Fn("24") > VersionKey::Fn("23"));
}

use super::super::Support::Binary::VersionKey;
