//! # Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(<SideCarRoot>) -> Result<String, String>`: delegates to
//!   `Common::Boundary::Check_Named(<SideCarRoot>, "sidecar", true)`; returns
//!   the exact counts when green and refuses as `sidecar_boundary refused:
//!   <detail>`.
//!
//! ## Limits
//!
//! - Runs the silent-null scan; text-only.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(SideCarRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(SideCarRoot, "sidecar", true)
}

use std::path::Path;
