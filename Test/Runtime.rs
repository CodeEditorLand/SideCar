//! # LibrarySideCar::Test::Runtime: CLI, version and serve entry gates
//!
//! ## Contract
//!
//! - Parses every binary's command surface and proves bare invocations yield no
//!   verb while the declared PascalCase verb parses and lowercase spelling is
//!   refused.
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

use std::process::Command;

use clap::Parser;

#[test]
fn sidecar_cli_parses_bare_vendor_and_version_identity() {
	assert!(
		LibrarySideCar::CLI::Root::Struct::try_parse_from(["SideCar"])
			.expect("the bare SideCar parser succeeds")
			.Verb
			.is_none(),
		"a bare invocation has no verb"
	);

	let Vendor = LibrarySideCar::CLI::Root::Struct::try_parse_from([
		"SideCar", "Vendor",
	])
	.expect("the Vendor verb parses");

	assert!(matches!(
		Vendor.Verb,
		Some(LibrarySideCar::CLI::Verb::Enum::Vendor)
	));

	assert!(
		LibrarySideCar::CLI::Root::Struct::try_parse_from([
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

#[test]
fn download_cli_parses_bare_and_vendor_verb() {
	assert!(
		LibrarySideCar::CLI::Download::Root::Struct::try_parse_from([
			"Download"
		])
		.expect("the bare Download parser succeeds")
		.Verb
		.is_none()
	);

	let Vendor = LibrarySideCar::CLI::Download::Root::Struct::try_parse_from([
		"Download", "Vendor",
	])
	.expect("the Download Vendor verb parses");

	assert!(matches!(
		Vendor.Verb,
		Some(LibrarySideCar::CLI::Download::Verb::Enum::Vendor)
	));

	assert!(
		LibrarySideCar::CLI::Download::Root::Struct::try_parse_from([
			"Download", "vendor"
		])
		.is_err()
	);
}

#[test]
fn serve_cli_parses_tree_node_and_port_flags() {
	let Parsed = LibrarySideCar::CLI::Serve::Root::Struct::try_parse_from([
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
		Some(LibrarySideCar::CLI::Serve::Verb::Enum::Serve {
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
		LibrarySideCar::CLI::Serve::Root::Struct::try_parse_from([
			"SideCarServe"
		])
		.expect("the bare SideCarServe parser succeeds")
		.Verb
		.is_none()
	);

	assert!(
		LibrarySideCar::CLI::Serve::Root::Struct::try_parse_from([
			"SideCarServe",
			"serve"
		])
		.is_err(),
		"a lowercase serve spelling is refused"
	);

	assert!(
		LibrarySideCar::CLI::Serve::Root::Struct::try_parse_from([
			"SideCarServe",
			"Serve",
			"--Port"
		])
		.is_err(),
		"a flag without its value is refused"
	);
}

#[test]
fn serve_run_refuses_a_tree_without_serve_js() {
	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Error = LibrarySideCar::CLI::Serve::Run::Fn(Some(
		LibrarySideCar::CLI::Serve::Verb::Enum::Serve {
			Tree:Some(Dir.path().to_path_buf()),

			Node:None,

			Port:None,
		},
	))
	.expect_err("a tree without serve.js is refused");

	assert!(Error.contains("has no serve.js"), "{Error}");
}

#[test]
fn binaries_report_the_manifest_version() {
	for (Binary, Name) in [
		(env!("CARGO_BIN_EXE_SideCar"), "SideCar"),
		(env!("CARGO_BIN_EXE_Download"), "Download"),
		(env!("CARGO_BIN_EXE_SideCarServe"), "SideCarServe"),
	] {
		let Output = Command::new(Binary)
			.arg("--version")
			.output()
			.expect("the binary runs");

		assert!(
			Output.status.success(),
			"{Name} --version failed: {}",
			String::from_utf8_lossy(&Output.stderr)
		);

		let Stdout = String::from_utf8_lossy(&Output.stdout);

		assert!(
			Stdout.contains(Name),
			"{Name} --version names the binary: {Stdout}"
		);

		assert!(
			Stdout.contains(env!("CARGO_PKG_VERSION")),
			"{Name} --version prints the manifest version: {Stdout}"
		);
	}
}

#[test]
fn serve_binary_refuses_non_file_node_and_missing_serve_js() {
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

#[cfg(unix)]
#[test]
fn serve_binary_launches_node_with_serve_args_and_propagates_exit() {
	use std::os::unix::fs::PermissionsExt;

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
}
