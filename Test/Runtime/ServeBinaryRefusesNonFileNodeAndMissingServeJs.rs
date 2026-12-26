//! # Runtime::ServeBinaryRefusesNonFileNodeAndMissingServeJs: the binary refuses a bad --Node and a tree without serve.js

#[test]
fn Fn() {

	let Tree = tempfile::tempdir().expect("a temporary directory");

	std::fs::write(Tree.path().join("serve.js"), b"")
		.expect("serve.js is written");

	let MissingNode = Tree.path().join("missing-node");

	let Output = Command::new(env!("CARGO_BIN_EXE_SideCarServe"))
		.arg("Serve")
		.arg("--Tree")
		.arg(Tree.path())
		.arg("--Node")
		.arg(&MissingNode)
		.output()
		.expect("the binary runs");

	assert!(!Output.status.success());

	assert!(
		String::from_utf8_lossy(&Output.stderr).contains("is not a file"),

		"{}",

		String::from_utf8_lossy(&Output.stderr)
	);

	let Empty = tempfile::tempdir().expect("a temporary directory");

	let Output = Command::new(env!("CARGO_BIN_EXE_SideCarServe"))
		.arg("Serve")
		.arg("--Tree")
		.arg(Empty.path())
		.arg("--Port")
		.arg("9123")
		.output()
		.expect("the binary runs");

	assert!(!Output.status.success());

	assert!(
		String::from_utf8_lossy(&Output.stderr).contains("has no serve.js"),

		"{}",

		String::from_utf8_lossy(&Output.stderr)
	);
}

use std::process::Command;
