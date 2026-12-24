//! # Download::Support::Layout::FindBaseSidecarDirectory: walk up to the SideCar crate root
//!
//! ## Contract
//!
//! - `Fn(<StartDir>) -> Option<PathBuf>`: walks up from `StartDir` looking for
//!   `Configuration/Source/Library.rs`, a `Cargo.toml` whose `package.name` is
//!   `SideCar` beside `Configuration/Source`, or `Element/SideCar/Cargo.toml`
//!   with the same name and layout.
//!
//! ## Limits
//!
//! - Returns `None` when no marker is found above `StartDir`.

/// Returns the root directory where all sidecars will be stored.
/// This is determined dynamically by walking up from the executable's
/// location until it finds a directory holding
/// `Configuration/Source/Library.rs`, a `Cargo.toml` whose `package.name` is
/// `SideCar` beside `Configuration/Source`, or `Element/SideCar/Cargo.toml`
/// with the same name and layout; it returns that directory or the
/// `Element/SideCar` subdirectory.
/// Walks up from `StartDir` looking for the SideCar crate root.
pub(in super::super::super) fn Fn(StartDir:&Path) -> Option<PathBuf> {
	// Start from the directory containing the executable and walk up the tree.
	let mut CurrentDir = StartDir;

	loop {
		// Check A: Does Configuration/Source/Library.rs exist in current
		// directory? → return current directory
		let LibraryRsPath =
			CurrentDir.join("Configuration").join("Source").join("Library.rs");

		if LibraryRsPath.exists() {
			return Some(CurrentDir.to_path_buf());
		}

		// Check B: Does a Cargo.toml exist in current directory with
		// package.name = "SideCar"? → return current directory
		let CargoTOMLPath = CurrentDir.join("Cargo.toml");

		if CargoTOMLPath.exists() {
			match fs::read_to_string(&CargoTOMLPath) {
				Ok(CargoContents) => {
					match toml::from_str::<toml::Value>(&CargoContents) {
						Ok(Manifest) => {
							match Manifest.get("package") {
								Some(Package) => {
									match S!(TOML_Text(Package, "name")) {
										Some(PackageName) => {
											if PackageName == "SideCar" {
												// Verify that Source
												// subdirectory exists as
												// additional confirmation.
												let SourceDir = CurrentDir
													.join("Configuration")
													.join("Source");

												if SourceDir.exists() {
													return Some(
														CurrentDir
															.to_path_buf(),
													);
												}
											}
										},

										None => {},
									}
								},

								None => {},
							}
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}

		// Check C: Does Element/SideCar/Cargo.toml exist relative to current
		// directory AND does it have package.name = "SideCar"? → return
		// Element/SideCar subdirectory path
		let SubdirCargoTOMLPath =
			CurrentDir.join("Element").join("SideCar").join("Cargo.toml");

		if SubdirCargoTOMLPath.exists() {
			match fs::read_to_string(&SubdirCargoTOMLPath) {
				Ok(CargoContents) => {
					match toml::from_str::<toml::Value>(&CargoContents) {
						Ok(Manifest) => {
							match Manifest.get("package") {
								Some(Package) => {
									match S!(TOML_Text(Package, "name")) {
										Some(PackageName) => {
											if PackageName == "SideCar" {
												// Verify that the
												// Element/SideCar/
												// Configuration/Source
												// subdirectory exists.
												let SourceDir = CurrentDir
													.join("Element")
													.join("SideCar")
													.join("Configuration")
													.join("Source");

												if SourceDir.exists() {
													// Return the full path to
													// the Element/SideCar
													// subdirectory.
													return Some(
														CurrentDir
															.join("Element")
															.join("SideCar"),
													);
												}
											}
										},

										None => {},
									}
								},

								None => {},
							}
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}

		// Move up one level.
		let NextDir = match CurrentDir.parent() {
			Some(Parent) => Parent,

			None => break None,
		};

		CurrentDir = NextDir;
	}
}

use std::fs;
use std::path::{Path, PathBuf};
