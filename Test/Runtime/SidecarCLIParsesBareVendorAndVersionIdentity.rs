//! # Runtime::SidecarCLIParsesBareVendorAndVersionIdentity: the SideCar parser and version identity

#[test]
fn Fn() {

	assert!(
		LibrarySideCar::CLI::Root::CLIRootRow::try_parse_from(["SideCar"])
			.expect("the bare SideCar parser succeeds")
			.Verb
			.is_none(),

		"a bare invocation has no verb"
	);

	let Vendor = LibrarySideCar::CLI::Root::CLIRootRow::try_parse_from([
		"SideCar", "Vendor",
	])
	.expect("the Vendor verb parses");

	assert!(matches!(
		Vendor.Verb,

		Some(LibrarySideCar::CLI::Verb::CLIVerbEnum::Vendor)
	));

	assert!(
		LibrarySideCar::CLI::Root::CLIRootRow::try_parse_from([
			"SideCar", "vendor"
		])
		.is_err(),

		"a lowercase verb spelling is refused"
	);

	assert_eq!(
		LibrarySideCar::CLI::Version::Identity,

		env!("CARGO_PKG_VERSION")
	);

	assert!(!LibrarySideCar::CLI::Version::Identity.is_empty());
}

use clap::Parser;
