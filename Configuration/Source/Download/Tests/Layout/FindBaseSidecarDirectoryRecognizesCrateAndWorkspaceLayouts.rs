//! # Download::Tests::Layout::FindBaseSidecarDirectoryRecognizesCrateAndWorkspaceLayouts: all three layouts resolve

use super::super::super::Support::Layout::FindBaseSidecarDirectory;

#[test]
fn Fn() {
	// Layout A: Configuration/Source/Library.rs directly in the crate.
	let Crate = tempfile::tempdir().expect("a temporary directory");

	std::fs::create_dir_all(Crate.path().join("Configuration/Source"))
		.expect("the source directory exists");

	std::fs::write(
		Crate.path().join("Configuration/Source/Library.rs"),
		b"",
	)
	.expect("Library.rs is written");

	let Deep = Crate.path().join("Target/debug");

	std::fs::create_dir_all(&Deep).expect("the build directory exists");

	assert_eq!(
		FindBaseSidecarDirectory::Fn(&Deep),
		Some(Crate.path().to_path_buf())
	);

	// Layout B: Cargo.toml names SideCar beside Configuration/Source.
	let ManifestCrate = tempfile::tempdir().expect("a temporary directory");

	std::fs::create_dir_all(
		ManifestCrate.path().join("Configuration/Source"),
	)
	.expect("the source directory exists");

	std::fs::write(
		ManifestCrate.path().join("Cargo.toml"),
		"[package]\nname = \"SideCar\"\n",
	)
	.expect("Cargo.toml is written");

	let Nested = ManifestCrate.path().join("Nested/Deep");

	std::fs::create_dir_all(&Nested).expect("the nested directory exists");

	assert_eq!(
		FindBaseSidecarDirectory::Fn(&Nested),
		Some(ManifestCrate.path().to_path_buf())
	);

	// Layout C: Element/SideCar/Cargo.toml under the workspace root.
	let Workspace = tempfile::tempdir().expect("a temporary directory");

	let Element = Workspace.path().join("Element/SideCar");

	std::fs::create_dir_all(Element.join("Configuration/Source"))
		.expect("the element source directory exists");

	std::fs::write(
		Element.join("Cargo.toml"),
		"[package]\nname = \"SideCar\"\n",
	)
	.expect("the element manifest is written");

	let WorkspaceDeep = Workspace.path().join("Target/debug");

	std::fs::create_dir_all(&WorkspaceDeep)
		.expect("the workspace build directory exists");

	assert_eq!(FindBaseSidecarDirectory::Fn(&WorkspaceDeep), Some(Element));

	// No marker anywhere above the start: refused.
	let Empty = tempfile::tempdir().expect("a temporary directory");

	assert_eq!(FindBaseSidecarDirectory::Fn(Empty.path()), None);
}
