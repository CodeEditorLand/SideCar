//! # Download::Tests::Catalog: platform matrix, sidecar list and version resolution tests

/// The platform matrix names every target.
mod ThePlatformMatrixNamesEveryTarget;

/// The sidecar list names the Node majors.
mod TheSidecarListNamesNodeMajors;

/// The resolver picks the latest patch of a major.
mod ResolveLatestPatchVersionPicksTheMajor;
