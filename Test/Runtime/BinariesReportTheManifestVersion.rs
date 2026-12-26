//! # Runtime::BinariesReportTheManifestVersion: every binary's --version names it and prints the manifest version

#[test]
fn Fn() {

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

use std::process::Command;
