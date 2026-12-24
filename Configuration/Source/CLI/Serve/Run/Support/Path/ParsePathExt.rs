//! # Run::Support::Path::ParsePathExt: parse a `PATHEXT` value
//!
//! ## Contract
//!
//! - `Fn(<Raw>) -> Vec<String>`: ordered executable suffixes, prefixing `.`
//!   when absent and falling back to `.COM;.EXE;.BAT;.CMD` when unset or
//!   empty.
//!
//! ## Limits
//!
//! - Empty entries are dropped; the fallback preserves the documented order.

/// Parses a `PATHEXT` value into ordered executable suffixes, falling back
/// to `.COM;.EXE;.BAT;.CMD` when unset or empty.
pub(in super::super::super) fn Fn(Raw:&str) -> Vec<String> {
	let Parsed:Vec<String> = Raw
		.split(';')
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| {
			match Each.starts_with('.') {
				true => Each.to_string(),

				false => format!(".{Each}"),
			}
		})
		.collect();

	if !Parsed.is_empty() {
		return Parsed;
	}

	[".COM", ".EXE", ".BAT", ".CMD"]
		.iter()
		.map(|Each| Each.to_string())
		.collect()
}
