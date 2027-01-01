//! # Runtime::DownloadCLIParsesBareAndVendorVerb: the Download parser accepts bare and Vendor only

#[test]
fn Fn() {
	assert!(
		LibrarySideCar::CLI::Download::Root::DownloadRootRow::try_parse_from([
			"Download"
		])
		.expect("the bare Download parser succeeds")
		.Verb
		.is_none()
	);

	let Vendor =
		LibrarySideCar::CLI::Download::Root::DownloadRootRow::try_parse_from([
			"Download", "Vendor",
		])
		.expect("the Download Vendor verb parses");

	assert!(matches!(
		Vendor.Verb,
		Some(LibrarySideCar::CLI::Download::Verb::DownloadVerbEnum::Vendor)
	));

	assert!(
		LibrarySideCar::CLI::Download::Root::DownloadRootRow::try_parse_from([
			"Download", "vendor"
		])
		.is_err()
	);
}

use clap::Parser;
