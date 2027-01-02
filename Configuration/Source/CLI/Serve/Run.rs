//! # CLI::Serve::Run: the one dispatcher for SideCarServe
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: resolve the Node binary
//!   (`--Node`, `Node`, the vendored `NODE/<version>/bin/node` for the current
//!   target triple or `node.exe` on Windows, then `node` on `PATH`) and the
//!   tree (`--Tree`, `LandTree`, or the current directory holding `serve.js`),
//!   then run `serve.js --port <Port> --without-connection-token` in the tree
//!   through `Hosted::Process::Run::Block` with inherited stdin and outputs.
//! - `MUST` default `Port` to the `Port` env var, then `8145` (`or_else`).
//! - `MUST` honour every `PATHEXT` entry when probing `node` on `PATH` on
//!   Windows, falling back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset or
//!   empty (mechanism: `Suffixes::Fn` + `Candidates::Fn`).
//! - Refuses an unresolvable tree, a tree without `serve.js`, an explicit
//!   `--Node` that is not a file, a `node` missing from `PATH`, and a child
//!   that cannot start (`could not start <node>: <cause>`); a child that runs
//!   and fails exits this process with its status, or `1` without a code
//!   (mechanism: `Outcome::ExitCode.unwrap_or(1)`).
//!
//! ## Limits
//!
//! - Resolves `node` on `PATH` before spawning; on Windows every `PATHEXT`
//!   entry is probed in order, or `.COM;.EXE;.BAT;.CMD` when unset or empty.
//! - Exits with the child's status instead of returning it, so a running
//!   server propagates it; the parent exits only after the child exits.
//!
//! Because: SideCar owns the vendored Node runtime, so its launcher belongs
//! here; private helpers `Triple`, `Vendored`, `Node` and `Tree` live in child
//! leaves of `Run` used by `Fn` alone.

mod Support;

#[cfg(test)]
mod Tests;

/// Dispatch one parsed verb to the launcher.
///
/// # Errors
///
/// Returns a message when the tree or the Node binary cannot be resolved or
/// the child cannot start or be waited on.
pub fn Fn(Verb: Option<ServeVerbEnum>) -> Result<(), String> {
	let (TreeArg, NodeArg, PortArg) = match Verb {
		None => (None, None, None),

		Some(ServeVerbEnum::Serve { Tree, Node, Port }) => (Tree, Node, Port),
	};

	let Port = PortArg
		.or_else(|| Hosted::Environment::Read::String("Port"))
		.unwrap_or_else(|| String::from("8145"));

	let Tree = Support::Directory::Tree::Fn(TreeArg)?;

	if !Tree.join("serve.js").is_file() {
		return Err(format!(
			"{} has no serve.js - run `Rest Server` first",
			Tree.display()
		));
	}

	let Node = Support::Binary::Node::Fn(NodeArg)?;

	Hosted::BestEffort_Stdout!(
		"SideCarServe: {} serve.js --port {Port} (in {})\n",
		Node.display(),
		Tree.display()
	);

	let Specification = Specification::New(&Node)
		.With_Arguments(
			["serve.js", "--port", Port.as_str(), "--without-connection-token"],
		)
		.With_WorkingDirectory(&Tree)
		.With_Stdin(Stdin::Inherit)
		.With_Stdout(Output::Inherit)
		.With_Stderr(Output::Inherit);

	let Outcome = Process_Run::Block(&Specification, &Cancellation::New())
		.map_err(|Why| format!("could not start {}: {Why}", Node.display()))?;

	std::process::exit(Outcome.ExitCode.unwrap_or(1));
}

use Hosted::Time::Scope::Scope as Cancellation;
use Hosted::Process::{
	Output::Output,
	Run as Process_Run,
	Specification::Specification,
	Stdin::Stdin,
};

use crate::CLI::Serve::Verb::ServeVerbEnum;
