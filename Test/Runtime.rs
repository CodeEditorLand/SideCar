//! # LibrarySideCar::Test::Runtime: CLI, version and serve entry gates
//!
//! ## Contract
//!
//! - Parses every binary's command surface and proves bare invocations yield no
//!   verb while the declared PascalCase verb parses and lowercase spelling is
//!   refused; one test per leaf under `Test/Runtime/`.
//! - Proves `--version` prints the manifest version for `SideCar`, `Download`
//!   and `SideCarServe`.
//! - Proves `SideCarServe` refuses a tree without `serve.js` and an explicit
//!   `--Node` that is not a file, and launches a child with the documented
//!   `serve.js --port <Port> --without-connection-token` arguments.
//!
//! ## Limits
//!
//! - The fake Node child is a POSIX shell script, so the launch test runs on
//!   Unix only; the refusal tests run everywhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Runtime/BinariesReportTheManifestVersion.rs"]
mod BinariesReportTheManifestVersion;

#[path = "Runtime/DownloadCLIParsesBareAndVendorVerb.rs"]
mod DownloadCLIParsesBareAndVendorVerb;

#[path = "Runtime/ServeBinaryLaunchesNodeWithServeArgsAndPropagatesExit.rs"]
mod ServeBinaryLaunchesNodeWithServeArgsAndPropagatesExit;

#[path = "Runtime/ServeBinaryRefusesNonFileNodeAndMissingServeJs.rs"]
mod ServeBinaryRefusesNonFileNodeAndMissingServeJs;

#[path = "Runtime/ServeCLIParsesTreeAndPortFlags.rs"]
mod ServeCLIParsesTreeAndPortFlags;

#[path = "Runtime/ServeRunRefusesATreeWithoutServeJs.rs"]
mod ServeRunRefusesATreeWithoutServeJs;

#[path = "Runtime/SidecarCLIParsesBareVendorAndVersionIdentity.rs"]
mod SidecarCLIParsesBareVendorAndVersionIdentity;
