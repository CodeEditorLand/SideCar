//! # Download::Tests::Integrity::SHA256FileHashesKnownBytes: the file hash matches the known digest

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Path = Dir.path().join("abc.bin");

	std::fs::write(&Path, b"abc").expect("the file is written");

	assert_eq!(
		SHA256File::Fn(&Path).expect("the file is hashed"),

		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert!(SHA256File::Fn(&Dir.path().join("missing")).is_err());
}

use super::super::super::Support::Network::SHA256File;
