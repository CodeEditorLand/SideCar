//! # Template: SideCar's crate-specific lexemes
//!
//! ## What this is
//!
//! The local `S!` lexicon for SideCar's TOML manifest reads. `toml::Value`
//! exposes `as_str` on the value, not on an `Option<&Value>` the way
//! `serde_json::Value` does, so the shared `Texted` atom cannot name it.
//!
//! ## Why it exists
//!
//! SideCar reads `package.name` from both the current directory manifest and
//! the workspace `Element/SideCar/Cargo.toml`; the same get-then-string motion
//! runs twice and stays local to this Element.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `S!` has only these arms.

use FactoryMacro::L;

L! {
	local S

	shape Toml_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.as_str())
	};
}

pub(crate) use S;
