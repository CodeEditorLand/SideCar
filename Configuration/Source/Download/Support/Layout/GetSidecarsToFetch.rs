//! # Download::Support::Layout::GetSidecarsToFetch: the sidecars and majors to vendor
//!
//! ## Contract
//!
//! - `Fn() -> BBTreeMap<String, Vec<String>>`: the sidecar names mapped to the
//!   major versions to fetch; currently `NODE` with 24 down to 16.
//!
//! ## Limits
//!
//! - Only `NODE` is listed; adding Deno is a code edit here.

/// Defines which sidecars and versions to fetch. This structure makes it
/// easy to add more sidecars like Deno in the future.
pub(in super::super::super) fn Fn() -> BBTreeMap<String, Vec<String>> {

	let mut Sidecars = BBTreeMap::new();

	Sidecars.insert(
		"NODE".to_string(),

		vec!["24", "23", "22", "21", "20", "19", "18", "17", "16"]
			.into_iter()
			.map(String::from)
			.collect(),
	);

	Sidecars
}

use bbtree::unsync::BBTreeMap;
