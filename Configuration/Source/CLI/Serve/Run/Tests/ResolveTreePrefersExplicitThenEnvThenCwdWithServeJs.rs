//! # Run::Tests::ResolveTreePrefersExplicitThenEnvThenCwdWithServeJs: tree resolution follows the documented precedence

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Empty = tempfile::tempdir().expect("a temporary directory");

	let WithEntry = tempfile::tempdir().expect("a temporary directory");

	std::fs::write(WithEntry.path().join("serve.js"), b"")
		.expect("serve.js is written");

	assert_eq!(
		ResolveTree::Fn(
			Some(PathBuf::from("/explicit")),

			Some(String::from("/env")),

			WithEntry.path().to_path_buf()
		),

		Ok(PathBuf::from("/explicit"))
	);

	assert_eq!(
		ResolveTree::Fn(
			None,

			Some(String::from("/env")),

			WithEntry.path().to_path_buf()
		),

		Ok(PathBuf::from("/env"))
	);

	assert_eq!(
		ResolveTree::Fn(None, None, WithEntry.path().to_path_buf()),

		Ok(WithEntry.path().to_path_buf())
	);

	let Error = ResolveTree::Fn(None, None, Empty.path().to_path_buf())
		.expect_err("a directory without serve.js is refused");

	assert!(Error.contains("no tree"), "{Error}");

	let _ = Dir;
}

use std::path::PathBuf;

use super::super::Support::Directory::ResolveTree;
