//! # Download::Tests::Catalog::ThePlatformMatrixNamesEveryTarget: the matrix names all five targets

#[test]
fn Fn() {

	let Matrix = GetPlatformMatrix::Fn();

	assert_eq!(Matrix.len(), 5);

	let Mac = Matrix
		.iter()
		.find(|Each| Each.DownloadIdentifier == "darwin-arm64")
		.expect("darwin-arm64 row");

	assert_eq!(Mac.ArchiveExtension, "tar.gz");

	assert_eq!(Mac.TauriTargetTriple, "aarch64-apple-darwin");

	let Windows = Matrix
		.iter()
		.find(|Each| Each.DownloadIdentifier == "win-x64")
		.expect("win-x64 row");

	assert_eq!(Windows.ArchiveExtension, "zip");

	assert_eq!(Windows.TauriTargetTriple, "x86_64-pc-windows-msvc");
}

use super::super::super::Support::Layout::GetPlatformMatrix;
