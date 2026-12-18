//! # SideCar::Assembly: the SideCar Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for SideCar: the materials it implements, the
//! provider keys it requires and the keys it provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold SideCar into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
	Name: "SideCar",

	Materials: [
		("Download", Survey, "Acquire", "url", "archive"),

		("Extract", Archive, "Recover", "archive", "tree"),

		("SideCarProcess", Motion, "Invoke", "binary", "process")
	],

	Requires: ["clock", "filesystem"],

	Provides: ["node-runtime"],
}
