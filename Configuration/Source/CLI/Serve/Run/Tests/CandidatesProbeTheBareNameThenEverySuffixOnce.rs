//! # Run::Tests::CandidatesProbeTheBareNameThenEverySuffixOnce: the bare name comes first and suffixes are deduped

#[test]
fn Fn() {

	assert_eq!(
		Candidates::Fn(
			"node",

			&vec![String::from(".EXE"), String::from(".CMD")]
		),

		vec!["node", "node.EXE", "node.CMD"]
	);

	// An empty suffix reproduces the bare name and is not probed twice.
	let Bare = vec![String::new()];

	assert_eq!(Candidates::Fn("node", &Bare), vec!["node"]);
}

use super::super::Support::Path::Candidates;
