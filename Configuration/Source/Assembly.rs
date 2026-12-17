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

use Backplane::{Backplane as Graph_Type, Connection, Edge, Node};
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
pub fn Addresses() -> Vec<String> {
	Materials().iter().filter_map(|Each| Each.Address()).collect()
}

/// SideCar's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	let mut Out = Declaration_Type::New("SideCar");

	for Each in Materials() {
		Out.Material(&Each.Name);
	}

	Out.Require("clock").Require("filesystem").Provide("node-runtime");

	Out
}

/// Fold SideCar's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let mut Nodes = vec![Node::Assembly("SideCar".to_string())];

	let mut Connections = Vec::new();

	for Each in Materials() {
		Each.Check()?;

		Nodes.push(Node::Material(Each.Name.clone()));

		Connections.push(Connection::New(
			Node::Assembly("SideCar".to_string()),
			Edge::Uses,
			Node::Material(Each.Name),
		));
	}

	let Declaration = Declaration();

	for Key in &Declaration.Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("SideCar".to_string()),
			Edge::Requires,
			Node::Provider(Key.clone()),
		));
	}

	for Key in &Declaration.Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly("SideCar".to_string()),
			Edge::Provides,
			Node::Provider(Key.clone()),
		));
	}

	let Out = Graph_Type::Fold(Nodes, Connections)
		.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}