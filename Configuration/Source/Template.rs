//! # Template: SideCar's crate-specific lexemes
//!
//! ## Contract
//!
//! - `S!`: the local `Lexeme::L` lexicon for SideCar's TOML manifest reads; it
//!   has only the `Toml_Text` arm.
//! - `Toml_Text(<Value>, <Key>) -> Option<&str>`: evaluates to
//!   `(<Value>).get(<Key>).and_then(|Each| Each.as_str())` - the string at
//!   `<Key>`, when present and a string.
//! - `MUST NOT` name a shape outside the declared arms (mechanism: `L!` macro
//!   expansion).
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

use Lexeme::L;

L! {
	local S

	shape Toml_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.as_str())
	};
}
