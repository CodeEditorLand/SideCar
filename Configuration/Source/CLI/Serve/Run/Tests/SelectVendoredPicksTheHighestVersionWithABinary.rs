//! # Run::Tests::SelectVendoredPicksTheHighestVersionWithABinary: the highest version holding a binary wins

#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("a temporary directory");

	for Version in ["9", "23", "24"] {
		let Bin = Root.path().join(Version).join("bin");

		std::fs::create_dir_all(&Bin).expect("the version directory exists");

		std::fs::write(Bin.join("node"), b"").expect("the binary exists");
	}

	// A directory without a binary is ignored even when its name sorts
	// high.
	std::fs::create_dir_all(Root.path().join("99")).expect("an empty version");

	assert_eq!(
		SelectVendored::Fn(Root.path(), "node"),
		Some(Root.path().join("24").join("bin").join("node"))
	);

	assert_eq!(SelectVendored::Fn(Root.path(), "missing"), None);

	assert_eq!(SelectVendored::Fn(&Root.path().join("absent"), "node"), None);
}

use Hosted::Platform::Node::Select_Vendored as SelectVendored;
