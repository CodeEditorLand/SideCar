//! # Runtime::ServeCLIParsesTreeAndPortFlags: the SideCarServe parser reads Tree, Node and Port

#[test]
fn Fn() {

	let Parsed = LibrarySideCar::CLI::Serve::Root::ServeRootRow::try_parse_from([
		"SideCarServe",

		"Serve",

		"--Tree",

		"/tmp/tree",

		"--Node",

		"/usr/bin/node",

		"--Port",

		"9123",
	])
	.expect("the Serve verb parses");

	match Parsed.Verb {
		Some(LibrarySideCar::CLI::Serve::Verb::ServeVerbEnum::Serve {
			Tree,
			Node,
			Port,
		}) => {
			assert_eq!(
				Tree.as_deref(),

				Some(std::path::Path::new("/tmp/tree"))
			);

			assert_eq!(
				Node.as_deref(),

				Some(std::path::Path::new("/usr/bin/node"))
			);

			assert_eq!(Port.as_deref(), Some("9123"));
		},

		None => panic!("Serve parsed to no verb"),
	}

	assert!(
		LibrarySideCar::CLI::Serve::Root::ServeRootRow::try_parse_from([
			"SideCarServe"
		])
		.expect("the bare SideCarServe parser succeeds")
		.Verb
		.is_none()
	);

	assert!(
		LibrarySideCar::CLI::Serve::Root::ServeRootRow::try_parse_from([
			"SideCarServe",

			"serve"
		])
		.is_err(),

		"a lowercase serve spelling is refused"
	);

	assert!(
		LibrarySideCar::CLI::Serve::Root::ServeRootRow::try_parse_from([
			"SideCarServe",

			"Serve",

			"--Port"
		])
		.is_err(),

		"a flag without its value is refused"
	);
}

use clap::Parser;
