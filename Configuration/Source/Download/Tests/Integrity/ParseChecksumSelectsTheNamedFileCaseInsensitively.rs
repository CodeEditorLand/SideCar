//! # Download::Tests::Integrity::ParseChecksumSelectsTheNamedFileCaseInsensitively: the digest lookup is case-insensitive

#[test]
fn Fn() {

	let Text = "\
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  node-v24.0.0-darwin-arm64.tar.gz
ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789  node-v24.0.0-linux-x64.tar.gz
";

	assert_eq!(
		ParseChecksum::Fn(Text, "node-v24.0.0-darwin-arm64.tar.gz").as_deref(),

		Some(
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		)
	);

	assert_eq!(
		ParseChecksum::Fn(Text, "node-v24.0.0-linux-x64.tar.gz").as_deref(),

		Some(
			"abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
		)
	);

	assert_eq!(ParseChecksum::Fn(Text, "node-v24.0.0-win-x64.zip"), None);
}

use super::super::super::Support::Network::ParseChecksum;
