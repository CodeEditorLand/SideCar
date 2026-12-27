//! # CLI::Serve::Run: the one dispatcher for SideCarServe
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: resolve the Node binary
//!   (`--Node`, the `Node` env var, the vendored `NODE/<version>/bin/node` for
//!   the current target triple or `NODE/<version>/node.exe` on Windows, then
//!   `node` found on `PATH`) and the tree (`--Tree`, `LandTree`, or the current
//!   directory when it holds `serve.js`), then run `serve.js --port <Port>
//!   --without-connection-token` in the tree.
//! - `MUST` default `Port` to the `Port` env var, then `8145` (mechanism:
//!   `or_else` fallback).
//! - `MUST` honour every `PATHEXT` entry when probing `node` on `PATH` on
//!   Windows, falling back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset or
//!   empty (mechanism: `Suffixes::Fn` + `Candidates::Fn`).
//! - Refuses an unresolvable tree, a tree without `serve.js`, an explicit
//!   `--Node` that is not a file, a `node` missing from `PATH`, and a child
//!   that cannot start (mechanism: `Result<(), String>`); a child that runs and
//!   fails exits this process with its status.
//!
//! ## Limits
//!
//! - Resolves `node` on `PATH` before spawning; on Windows every `PATHEXT`
//!   entry is probed, in the order `PATHEXT` lists them, and
//!   `.COM;.EXE;.BAT;.CMD` is used when `PATHEXT` is unset or empty.
//! - Exits the process with the child's status instead of returning it, so a
//!   running server propagates its own exit code.
//!
//! Because: SideCar owns the vendored Node runtime, so the launcher for the
//! served tree belongs here.
//!
//! Implementation detail: `Triple`, `Vendored`, `Node` and `Tree` are private
//! helpers used by `Fn` alone and live in child leaves of `Run`.

mod Support;

#[cfg(test)]
mod Tests;

/// Dispatch one parsed verb to the launcher.
///
/// # Errors
///
/// Returns a message when the tree or the Node binary cannot be resolved or
/// the child cannot start.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {
	let (TreeArg, NodeArg, PortArg) = match Verb {
		None => (None, None, None),

		Some(Enum::Serve { Tree, Node, Port }) => (Tree, Node, Port),
	};

	let Port = PortArg
		.or_else(|| std::env::var("Port").ok())
		.unwrap_or_else(|| String::from("8145"));

	let Tree = Support::Directory::Tree::Fn(TreeArg)?;

	if !Tree.join("serve.js").is_file() {
		return Err(format!(
			"{} has no serve.js - run `Rest Server` first",
			Tree.display()
		));
	}

	let Node = Support::Binary::Node::Fn(NodeArg)?;

	let _ = ::std::io::Write::write_fmt(
		&mut ::std::io::stdout(),
		::std::format_args!(
			"SideCarServe: {} serve.js --port {Port} (in {})\n",
			Node.display(),
			Tree.display()
		),
	);

	match Command::new(&Node)
		.arg("serve.js")
		.arg("--port")
		.arg(&Port)
		.arg("--without-connection-token")
		.current_dir(&Tree)
		.status()
	{
		Ok(Each) => {
			std::process::exit(Each.code().unwrap_or(1));
		},

		Err(Why) => Err(format!("could not start {}: {Why}", Node.display())),
	}
}

use std::process::Command;

use crate::CLI::Serve::Verb::Enum;
