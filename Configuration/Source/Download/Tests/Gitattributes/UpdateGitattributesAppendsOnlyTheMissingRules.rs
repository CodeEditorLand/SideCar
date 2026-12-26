//! # Download::Tests::Gitattributes::UpdateGitattributesAppendsOnlyTheMissingRules: only missing rules are appended

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Path = Dir.path().join(".gitattributes");

	std::fs::write(
		&Path,

		"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text\n",
	)
	.expect("the partial file is written");

	UpdateGitattributes::Fn(Dir.path()).expect("missing rules are appended");

	let Text = std::fs::read_to_string(&Path).expect("the file is read");

	assert_eq!(
		Text.matches(
			"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text"
		)
		.count(),

		1,

		"an existing rule is not duplicated"
	);

	assert!(
		Text.contains(
			"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text"
		)
	);
}

use super::super::super::Support::Layout::UpdateGitattributes;
