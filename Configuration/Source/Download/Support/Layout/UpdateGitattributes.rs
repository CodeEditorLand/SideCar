//! # Download::Support::Layout::UpdateGitattributes: keep `.gitattributes` LFS rules current
//!
//! ## Contract
//!
//! - `Fn(<BaseDirectory>) -> Result<()>`: creates `.gitattributes` with the
//!   header and LFS rules when missing, or appends only the missing rules.
//!
//! ## Limits
//!
//! - Existing rules are detected by substring; blank and comment lines are
//!   skipped when checking.

/// Manages the `.gitattributes` file to ensure binaries are tracked by Git LFS.
/// If the file does not exist, it is created. If it exists, missing rules are
/// appended.
pub(in super::super::super) fn Fn(BaseDirectory:&Path) -> Result<()> {

	const AttributesHeader:&str = include_str!("../../GitAttributes");

	const AttributesRules:&[&str] = &[
		"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/node.exe filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/npm filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/npx filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/bin/corepack filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npm filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npm.cmd filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npx filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/npx.cmd filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/corepack filter=lfs diff=lfs merge=lfs -text",

		"**/NODE/**/corepack.cmd filter=lfs diff=lfs merge=lfs -text",

		"",

		"# --- Rules for the SideCar build artifacts ---",

		"",

		"Target/debug/*.exe filter=lfs diff=lfs merge=lfs -text",

		"Target/release/*.exe filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text",

		"Target/release/SideCar filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/Download filter=lfs diff=lfs merge=lfs -text",

		"Target/release/Download filter=lfs diff=lfs merge=lfs -text",

		"",

		"Target/debug/SideCarServe filter=lfs diff=lfs merge=lfs -text",

		"Target/release/SideCarServe filter=lfs diff=lfs merge=lfs -text",
	];

	let GitattributesPath = BaseDirectory.join(".gitattributes");

	if !GitattributesPath.exists() {
		info!("Creating .gitattributes file to track binaries with Git LFS.");

		let mut File = File::create(&GitattributesPath).with_context(|| {
			format!(
				"Failed to create .gitattributes file at {:?}",

				GitattributesPath
			)
		})?;

		writeln!(File, "{}", AttributesHeader)?;

		for Rule in AttributesRules {
			// This will write a blank line for any empty strings in the array
			writeln!(File, "{}", Rule)?;
		}
	} else {
		info!(".gitattributes file found. Verifying LFS rules...");

		let Content = fs::read_to_string(&GitattributesPath)?;

		let MissingRules:Vec<_> = AttributesRules
			.iter()

			// Filter out blank lines and comments from the check
			.filter(|rule| !rule.is_empty() && !rule.starts_with('#'))
			.filter(|rule| !Content.contains(*rule))
			.collect();

		if !MissingRules.is_empty() {
			info!(
				"Adding {} missing LFS rules to .gitattributes.",

				MissingRules.len()
			);

			let mut File = fs::OpenOptions::new()
				.append(true)
				.open(&GitattributesPath)
				.with_context(|| {
					format!(
						"Failed to open .gitattributes for appending at {:?}",

						GitattributesPath
					)
				})?;

			writeln!(
				File,

				"\n\n# --- Rules Automatically Added by Vendor Script ---"
			)?;

			for Rule in MissingRules {
				writeln!(File, "{}", Rule)?;
			}
		} else {
			info!(".gitattributes is already up to date.");
		}
	}

	Ok(())
}

use std::{
	fs::{self, File},
	io::Write,
	path::Path,
};

use anyhow::{Context, Result};

use log::info;
