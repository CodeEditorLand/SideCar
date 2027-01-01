//! # Boundary::Report: the product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(<SideCarRoot>) -> Result<Summary::BoundarySummaryType, String>`: delegates to
//!   `Common::Boundary::Report_With(<SideCarRoot>, true)` (silent-null scan
//!   enabled).
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST.

/// Builds the boundary report for `SideCarRoot`.
pub fn Fn(SideCarRoot:&Path) -> Result<Summary::BoundarySummaryType, String> {

	Common::Boundary::Report_With(SideCarRoot, true)
}

use std::path::Path;

use super::Summary;
