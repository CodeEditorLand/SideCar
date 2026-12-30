//! # Download::Tests::Gitattributes::UpdateGitattributesCreatesAndIsIdempotent: creating the file is idempotent

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("a temporary directory");

	UpdateGitattributes::Fn(Dir.path()).expect("the file is created");

	let Path = Dir.path().join(".gitattributes");

	let First = std::fs::read_to_string(&Path).expect("the file is read");

	assert!(
		First.contains(
			"Target/debug/SideCar filter=lfs diff=lfs merge=lfs -text"
		)
	);

	assert!(
		First.contains(
			"**/NODE/**/bin/node filter=lfs diff=lfs merge=lfs -text"
		)
	);

	assert!(First.contains(
		"Target/debug/SideCarServe filter=lfs diff=lfs merge=lfs -text"
	));

	UpdateGitattributes::Fn(Dir.path()).expect("the second run succeeds");

	assert_eq!(
		First,

		std::fs::read_to_string(&Path).expect("the file is read again"),

		"a second run adds nothing"
	);
}

use super::super::super::Support::Layout::UpdateGitattributes;
