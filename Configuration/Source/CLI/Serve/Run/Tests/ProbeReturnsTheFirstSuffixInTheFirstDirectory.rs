//! # Run::Tests::ProbeReturnsTheFirstSuffixInTheFirstDirectory: suffix and directory order both decide the hit

#[test]
fn Fn() {

	let First = tempfile::tempdir().expect("a temporary directory");

	let Second = tempfile::tempdir().expect("a temporary directory");

	std::fs::write(First.path().join("node.CMD"), b"")
		.expect("the first candidate is written");

	std::fs::write(Second.path().join("node.EXE"), b"")
		.expect("the second candidate is written");

	let Names =
		Candidates::Fn("node", &[String::from(".EXE"), String::from(".CMD")]);

	assert_eq!(
		Probe::Fn(
			&[First.path().to_path_buf(), Second.path().to_path_buf()],

			&Names
		),

		Some(First.path().join("node.CMD")),

		"the suffix order and directory order both decide the hit"
	);

	assert_eq!(
		Probe::Fn(&[Second.path().to_path_buf()], &Names),

		Some(Second.path().join("node.EXE"))
	);

	assert_eq!(
		Probe::Fn(&[First.path().to_path_buf()], &[String::from("missing")]),

		None
	);
}

use super::super::Support::Path::{Candidates, Probe};
