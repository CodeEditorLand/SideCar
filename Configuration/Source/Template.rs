//! # Template: SideCar's crate-specific lexemes
//!
//! ## Contract
//!
//! - `S!`: the local `Lexeme::L` lexicon for SideCar; it inherits the shared
//!   Factory shapes and adds one crate-specific shape, `TOML_Text`, for TOML
//!   manifest reads.
//! - `TOML_Text(<Value>, <Key>) -> Option<&str>`: evaluates to
//!   `(<Value>).get(<Key>).and_then(|Each| Each.as_str())` - the string at
//!   `<Key>`, when present and a string.
//! - `MUST NOT` name a shape outside the shared Factory lexicon and `TOML_Text`
//!   (mechanism: `L!` macro expansion).
//! - Refuses a shape whose fold fails at the shape's name span (mechanism:
//!   macro expansion).
//!
//! ## Limits
//!
//! - Local to SideCar's TOML manifest reads; it does not replace the shared
//!   `Texted` atom for `serde_json::Value` or add any other shape.
//!
//! Because: `toml::Value` exposes `as_str` on the value rather than on an
//! `Option<&Value>` the way `serde_json::Value` does.

L! {
	local S

	shape TOML_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.as_str())
	};
}

use Lexeme::L;
