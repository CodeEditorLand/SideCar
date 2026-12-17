//! # SideCar::Assembly: the SideCar Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for SideCar: the materials it implements, the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials SideCar implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New(
			"Download",
			Division::Survey,
			"Acquire",
			"url",
			"archive",
		),
		Material::New(
			"Extract",
			Division::Archive,
			"Recover",
			"archive",
			"tree",
		),
		Material::New(
			"SideCarProcess",
			Division::Motion,
			"Invoke",
			"binary",
			"process",
		),
	]
}

/// The Division/Operation address of each material SideCar implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// SideCar's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"SideCar",
		&Materials(),
		&["clock", "filesystem"],
		&["node-runtime"],
	)
}

/// Fold SideCar's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
