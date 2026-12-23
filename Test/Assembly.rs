//! # LibrarySideCar::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(SideCar, "SideCar")`: generates the
//!   test that folds and validates `LibrarySideCar::Assembly::Graph`.
//! - `MUST` pass `Check` with every material carrying an address.
//! - Refuses a graph that fails to fold or a material without an address when
//!   the generated test runs (mechanism: test assertion).
//!
//! ## Limits
//!
//! - Nothing at this level: test declaration only; `LibrarySideCar::Assembly`
//!   owns the materials and keys it checks.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibrarySideCar as SideCar;

Compositional::Element_Assembly_Test!(SideCar, "SideCar");
