//! # SideCar::Build: bake the crate version
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: emits
//!   `CARGO_PKG_VERSION` from `Cargo.toml` and declares rerun triggers for the
//!   manifest and `Resource/dns-override.js`.
//! - `MUST` take the version from the manifest, never a hardcoded literal.
//! - Refuses an unreadable or unparsable `Cargo.toml` by propagating the error
//!   out of `main` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The manifest read is delegated to
//!   `Compositional::Environment::Package_Boilerplate`; this file owns only the
//!   watch of `Resource/dns-override.js` and the emit.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Compositional::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Compositional::Environment::Package_Boilerplate(&mut Directives)?;

	let Package = std::env::current_dir()?;

	Maintain::Identity::Emit::Fn(&mut Directives, &Package)?;

	Directives.Watch("Resource/dns-override.js");

	Directives.Emit()?;

	Ok(())
}
