//! # Run::Support::Path::Candidates: candidate file names for a bare command
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Suffixes>) -> Vec<String>`: the bare name first, then each
//!   suffix, with no candidate repeated.
//!
//! ## Limits
//!
//! - An empty suffix reproduces the bare name and is not added twice.

/// Candidate file names for `Name`: the bare name first, then each suffix,
/// with no candidate repeated.
pub(in super::super::super) fn Fn(
	Name: &str,

	Suffixes: &[String],
) -> Vec<String> {
	let mut Out: Vec<String> = vec![Name.to_string()];

	for Each in Suffixes {
		let Candidate = format!("{Name}{Each}");

		if !Out.contains(&Candidate) {
			Out.push(Candidate);
		}
	}

	Out
}
