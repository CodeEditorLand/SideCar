//! # Run::Tests: the SideCarServe launcher unit tests
//!
//! ## Contract
//!
//! - One test per leaf: `CandidatesProbeTheBareNameThenEverySuffixOnce`,
//!   `ProbeReturnsTheFirstSuffixInTheFirstDirectory`,
//!   `PathExtParsesEntriesAndFallsBackWhenEmpty`,
//!   `VersionKeyOrdersMajorsNumerically`,
//!   `SelectVendoredPicksTheHighestVersionWithABinary`,
//!   `SelectVendoredAcceptsTheWindowsRootLayout`,
//!   `ResolveNodeHonoursPrecedenceAndRejectsBadExplicit` and
//!   `ResolveTreePrefersExplicitThenEnvThenCWDWithServeJs`.
//!
//! ## Limits
//!
//! - Uses temporary directories only; no Node process is spawned.

mod CandidatesProbeTheBareNameThenEverySuffixOnce;

mod PathExtParsesEntriesAndFallsBackWhenEmpty;

mod ProbeReturnsTheFirstSuffixInTheFirstDirectory;

mod ResolveNodeHonoursPrecedenceAndRejectsBadExplicit;

mod ResolveTreePrefersExplicitThenEnvThenCWDWithServeJs;

mod SelectVendoredPicksTheHighestVersionWithABinary;

mod SelectVendoredAcceptsTheWindowsRootLayout;

mod VersionKeyOrdersMajorsNumerically;
