//! Tests for `SideCar::Assembly` (the SideCar Element's `Materia::Assembly` declaration).
//!
//! `Assembly::Graph` must fold and validate, and the declaration must pass
//! `Check` with every material carrying an address.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use SideCar::Assembly;

#[test]
fn Assembly_Graph_Validates() {
	let Graph = Assembly::Graph().expect("the SideCar graph folds and validates");

	assert!(!Graph.Nodes.is_empty());

	assert!(Graph.Validate().is_ok());

	assert!(!Assembly::Materials().is_empty());

	assert!(!Assembly::Addresses().is_empty());

	Assembly::Declaration()
		.Check()
		.expect("the SideCar declaration passes Check");
}
