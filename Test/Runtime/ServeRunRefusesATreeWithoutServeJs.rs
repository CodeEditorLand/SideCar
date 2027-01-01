//! # Runtime::ServeRunRefusesATreeWithoutServeJs: the dispatcher refuses a tree without serve.js

#[test]
fn Fn() {
	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Error = LibrarySideCar::CLI::Serve::Run::Fn(Some(
		LibrarySideCar::CLI::Serve::Verb::ServeVerbEnum::Serve {
			Tree: Some(Dir.path().to_path_buf()),

			Node: None,

			Port: None,
		},
	))
	.expect_err("a tree without serve.js is refused");

	assert!(Error.contains("has no serve.js"), "{Error}");
}
