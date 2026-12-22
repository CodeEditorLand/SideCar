//! # LibrarySideCar::Assembly: the SideCar Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!`: declares `SideCar` with materials
//!   `Download` (Survey, Acquire, `url` -> `archive`), `Extract` (Archive,
//!   Recover, `archive` -> `tree`) and `SideCarProcess` (Motion, Invoke,
//!   `binary` -> `process`); requires `clock` and `filesystem` and provides
//!   `node-runtime`.
//! - `MUST` keep every material's Operation inside its Division.
//! - Refuses an unnamed material or a duplicate key (mechanism: macro expansion
//!   of the assembly declaration).
//!
//! ## Limits
//!
//! - Nothing at this level: macro declaration only; the expansion owns graph
//!   folding and validation.

Compositional::Element_Assembly! {
	Name: "SideCar",

	Materials: [
		("Download", Survey, "Acquire", "url", "archive"),

		("Extract", Archive, "Recover", "archive", "tree"),

		("SideCarProcess", Motion, "Invoke", "binary", "process")
	],

	Requires: ["clock", "filesystem"],

	Provides: ["node-runtime"],
}
