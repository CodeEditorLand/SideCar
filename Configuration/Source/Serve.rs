//! # SideCar::Serve: launch the node server for a derived tree
//!
//! ## Contract
//!
//! - `main()`: resolves the Node binary (`--node <Path>`, the `Node` env var,
//!   the vendored `NODE/<version>/bin/node` for the current target triple, then
//!   `node` on `PATH`) and runs `serve.js --port <Port>
//!   --without-connection-token` in the tree directory.
//! - `MUST` default `<Port>` to the `Port` env var, then `8145`.
//! - Refuses an unknown argument (exit 2), an unresolvable tree (exit 2), a
//!   tree without `serve.js` (exit 2, naming the path), an explicit `--node`
//!   that is not a file (exit 1), and a child that cannot start (exit 1)
//!   (mechanism: `Result` mapped to `process::exit`).
//! - Propagates a child that runs and fails as this process's exit status.
//!
//! ## Limits
//!
//! - Does not check that `node` on `PATH` exists before spawning; absence
//!   surfaces as a spawn error.
//!
//! Because: SideCar owns the vendored Node runtime, so the launcher for the
//! served tree belongs here.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
#[path = "Template.rs"]
mod Template;

use std::{
	path::{Path, PathBuf},
	process::Command,
};

/// The target triple directory SideCar vendors Node under.
fn Triple() -> String {
	let Arch = match std::env::consts::ARCH {
		"aarch64" => "aarch64",

		"x86_64" => "x86_64",

		Other => Other,
	};

	let Os = match std::env::consts::OS {
		"macos" => "apple-darwin",

		"linux" => "unknown-linux-gnu",

		"windows" => "pc-windows-msvc",

		Other => Other,
	};

	format!("{Arch}-{Os}")
}

/// The vendored Node binary for this platform from the highest-sorting
/// version directory, if one exists.
fn Vendored() -> Option<PathBuf> {
	let Root =
		Path::new(env!("CARGO_MANIFEST_DIR")).join(Triple()).join("NODE");

	let Entries = std::fs::read_dir(&Root).ok()?;

	let Binary = match std::env::consts::OS {
		"windows" => "node.exe",

		_ => "node",
	};

	let mut Versions:Vec<(String, PathBuf)> = Entries
		.flatten()
		.filter_map(|Each| {
			let Version = S!(Each.file_name() |> Lossy);

			let Candidate = Each.path().join("bin").join(Binary);

			match Candidate.is_file() {
				true => Some((Version, Candidate)),

				false => None,
			}
		})
		.collect();

	Versions.sort_by(|A, B| B.0.cmp(&A.0));

	Versions.into_iter().next().map(|(_, Path)| Path)
}

/// The Node binary to run: explicit path, `Node` env var, vendored, or `node`
/// on `PATH`.
fn Node(Explicit:Option<PathBuf>) -> Result<PathBuf, String> {
	if let Some(Each) = Explicit {
		if Each.is_file() {
			return Ok(Each);
		}

		return Err(format!("--node {} is not a file", Each.display()));
	}

	if let Ok(Each) = std::env::var("Node") {
		let Path = PathBuf::from(&Each);

		if Path.is_file() {
			return Ok(Path);
		}
	}

	if let Some(Each) = Vendored() {
		return Ok(Each);
	}

	Ok(PathBuf::from("node"))
}

/// The tree directory: `--tree`, `LandTree`, or the current directory when it
/// holds `serve.js`.
fn Tree(Explicit:Option<PathBuf>) -> Result<PathBuf, String> {
	if let Some(Each) = Explicit {
		return Ok(Each);
	}

	if let Ok(Each) = std::env::var("LandTree") {
		return Ok(PathBuf::from(Each));
	}

	let Current = std::env::current_dir()
		.map_err(|Cause| format!("current directory: {Cause}"))?;

	if Current.join("serve.js").is_file() {
		return Ok(Current);
	}

	Err("no tree: pass --tree <dir>, set LandTree, or run from the directory \
	     that holds serve.js"
		.to_string())
}

fn main() {
	let Arguments:Vec<String> = std::env::args().skip(1).collect();

	let mut TreeArg:Option<PathBuf> = None;

	let mut NodeArg:Option<PathBuf> = None;

	let mut Port:String =
		std::env::var("Port").unwrap_or_else(|_| "8145".into());

	let mut Index = 0usize;

	while Index < Arguments.len() {
		match Arguments[Index].as_str() {
			"--tree" => {
				Index += 1;

				TreeArg = Arguments.get(Index).map(PathBuf::from);
			},

			"--node" => {
				Index += 1;

				NodeArg = Arguments.get(Index).map(PathBuf::from);
			},

			"--port" => {
				Index += 1;

				match Arguments.get(Index) {
					Some(Each) => {
						Port = Each.clone();
					},

					None => {},
				}
			},

			Other => {
				eprintln!("SideCarServe: unknown argument {Other}");

				std::process::exit(2);
			},
		}

		Index += 1;
	}

	let Tree = S!(Take_Ok(Tree(TreeArg), Each, Why, {
		eprintln!("SideCarServe: {Why}");

		std::process::exit(2);
	}));

	let Entry = Tree.join("serve.js");

	if !Entry.is_file() {
		eprintln!(
			"SideCarServe: {} has no serve.js - run `Rest server` first",
			Tree.display()
		);

		std::process::exit(2);
	}

	let Node = S!(Take_Ok(Node(NodeArg), Each, Why, {
		eprintln!("SideCarServe: {Why}");

		std::process::exit(1);
	}));

	println!(
		"SideCarServe: {} serve.js --port {Port} (in {})",
		Node.display(),
		Tree.display()
	);

	let Status = Command::new(&Node)
		.arg("serve.js")
		.arg("--port")
		.arg(&Port)
		.arg("--without-connection-token")
		.current_dir(&Tree)
		.status();

	match Status {
		Ok(Each) => {
			std::process::exit(Each.code().unwrap_or(1));
		},

		Err(Why) => {
			eprintln!(
				"SideCarServe: could not start {}: {Why}",
				Node.display()
			);

			std::process::exit(1);
		},
	}
}
