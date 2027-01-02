//! # Run::Tests::SelectVendoredAcceptsTheWindowsRootLayout: the Windows distribution keeps node.exe at the version root

#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("a temporary directory");

	for Version in ["22", "24"] {
		let VersionDir = Root.path().join(Version);

		std::fs::create_dir_all(&VersionDir)
			.expect("the version directory exists");

		std::fs::write(VersionDir.join("node.exe"), b"")
			.expect("the Windows binary exists");
	}

	assert_eq!(
		SelectVendored::Fn(Root.path(), "node.exe"),
		Some(Root.path().join("24").join("node.exe"))
	);

	assert_eq!(SelectVendored::Fn(Root.path(), "node"), None);
}

use Hosted::Platform::Node::Select_Vendored as SelectVendored;
