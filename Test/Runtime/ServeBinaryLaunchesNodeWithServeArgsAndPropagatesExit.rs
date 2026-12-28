//! # Runtime::ServeBinaryLaunchesNodeWithServeArgsAndPropagatesExit: the binary launches node with the documented args

#[cfg(unix)]
#[test]
fn Fn() {

	let Tree = tempfile::tempdir().expect("a temporary directory");

	std::fs::write(Tree.path().join("serve.js"), b"")
		.expect("serve.js is written");

	let Node = Tree.path().join("fake-node");

	std::fs::write(
		&Node,

		"#!/bin/sh\nprintf 'node-args:%s\\n' \"$*\"\nexit 7\n",
	)
	.expect("the fake node script is written");

	std::fs::set_permissions(&Node, std::fs::Permissions::from_mode(0o755))
		.expect("the fake node script is executable");

	let Output = Command::new(env!("CARGO_BIN_EXE_SideCarServe"))
		.arg("Serve")
		.arg("--Tree")
		.arg(Tree.path())
		.arg("--Node")
		.arg(&Node)
		.arg("--Port")
		.arg("9123")
		.output()
		.expect("the binary runs");

	assert_eq!(
		Output.status.code(),

		Some(7),

		"the child's exit status is propagated"
	);

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	assert!(
		Stdout.contains(
			"node-args:serve.js --port 9123 --without-connection-token"
		),

		"{Stdout}"
	);

	use std::os::unix::fs::PermissionsExt;
}

use std::process::Command;
