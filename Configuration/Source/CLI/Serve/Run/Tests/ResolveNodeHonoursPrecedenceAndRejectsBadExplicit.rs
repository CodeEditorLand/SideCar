//! # Run::Tests::ResolveNodeHonoursPrecedenceAndRejectsBadExplicit: Node resolution follows the documented precedence

#[test]
fn Fn() {

	let Dir = tempfile::tempdir().expect("a temporary directory");

	let Explicit = Dir.path().join("explicit-node");

	let Env = Dir.path().join("env-node");

	let Vendored = Dir.path().join("vendored-node");

	let PathNode = Dir.path().join("path-node");

	for Each in [&Explicit, &Env, &Vendored, &PathNode] {
		std::fs::write(Each, b"").expect("the node file is written");
	}

	assert_eq!(
		ResolveNode::Fn(
			Some(Explicit.clone()),

			Some(Env.display().to_string()),

			Some(Vendored.clone()),

			Some(PathNode.clone())
		),

		Ok(Explicit.clone())
	);

	let Missing = Dir.path().join("missing-node");

	let Error = ResolveNode::Fn(Some(Missing.clone()), None, None, None)
		.expect_err("an explicit non-file is refused");

	assert!(Error.contains("is not a file"), "{Error}");

	// A non-file `Node` value falls through to the vendored build.
	assert_eq!(
		ResolveNode::Fn(
			None,

			Some(Missing.display().to_string()),

			Some(Vendored.clone()),

			Some(PathNode.clone())
		),

		Ok(Vendored.clone())
	);

	assert_eq!(
		ResolveNode::Fn(
			None,

			None,

			Some(Vendored.clone()),

			Some(PathNode.clone())
		),

		Ok(Vendored)
	);

	assert_eq!(
		ResolveNode::Fn(None, None, None, Some(PathNode.clone())),

		Ok(PathNode)
	);

	let Error = ResolveNode::Fn(None, None, None, None)
		.expect_err("no node anywhere is refused");

	assert!(Error.contains("no node"), "{Error}");
}

use super::super::Support::Binary::ResolveNode;
