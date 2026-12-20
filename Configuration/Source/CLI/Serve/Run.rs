//! # CLI::Serve::Run: the one dispatcher for SideCarServe
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: resolve the Node binary
//!   (`--Node`, the `Node` env var, the vendored `NODE/<version>/bin/node` for
//!   the current target triple, then `node` found on `PATH`) and the tree
//!   (`--Tree`, `LandTree`, or the current directory when it holds `serve.js`),
//!   then run `serve.js --port <Port> --without-connection-token` in the tree.
//! - `MUST` default `Port` to the `Port` env var, then `8145` (mechanism:
//!   `or_else` fallback).
//! - `MUST` honour every `PATHEXT` entry when probing `node` on `PATH` on
//!   Windows, falling back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset or
//!   empty (mechanism: `Suffixes` + `Candidates`).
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
//! helpers used by `Fn` alone.

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use crate::CLI::Serve::Verb::Enum;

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

/// Orders two version directory names newest first.
///
/// A leading numeric component is compared as a number so `24` sorts above
/// `9`; names without a numeric prefix fall back to lexical order.
fn VersionKey(Name:&str) -> (Option<u64>, String) {

	let Digits = Name
		.trim_start_matches('v')
		.split(|Each:char| !Each.is_ascii_digit())
		.next()
		.unwrap_or("");

	let Numeric = match Digits.is_empty() {
		true => None,

		false => Digits.parse::<u64>().ok(),
	};

	(Numeric, Name.to_string())
}

/// Selects the vendored Node binary under `Root` from the highest version
/// directory that holds `<version>/bin/<Binary>`, if one exists.
fn SelectVendored(Root:&Path, Binary:&str) -> Option<PathBuf> {

	let Entries = std::fs::read_dir(Root).ok()?;

	let mut Versions:Vec<(String, PathBuf)> = Entries
		.flatten()
		.filter_map(|Each| {
			let Version = Each.file_name().to_string_lossy().to_string();

			let Candidate = Each.path().join("bin").join(Binary);

			match Candidate.is_file() {
				true => Some((Version, Candidate)),

				false => None,
			}
		})
		.collect();

	Versions.sort_by(|A, B| VersionKey(&B.0).cmp(&VersionKey(&A.0)));

	Versions.into_iter().next().map(|(_, Path)| Path)
}

/// The vendored Node binary for this platform from the highest-sorting
/// version directory, if one exists.
fn Vendored() -> Option<PathBuf> {

	let Root =
		Path::new(env!("CARGO_MANIFEST_DIR")).join(Triple()).join("NODE");

	let Binary = match std::env::consts::OS {
		"windows" => "node.exe",

		_ => "node",
	};

	SelectVendored(&Root, Binary)
}

/// Parses a `PATHEXT` value into ordered executable suffixes, falling back
/// to `.COM;.EXE;.BAT;.CMD` when unset or empty.
fn ParsePathExt(Raw:&str) -> Vec<String> {

	let Parsed:Vec<String> = Raw
		.split(';')
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| {
			match Each.starts_with('.') {
				true => Each.to_string(),

				false => format!(".{Each}"),
			}
		})
		.collect();

	if !Parsed.is_empty() {
		return Parsed;
	}

	[".COM", ".EXE", ".BAT", ".CMD"]
		.iter()
		.map(|Each| Each.to_string())
		.collect()
}

/// Executable name suffixes probed for a bare command name.
///
/// On Windows every `PATHEXT` entry is honoured, in the order the variable
/// lists them, falling back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset
/// or empty. Elsewhere the platform executable suffix is the only one.
fn Suffixes() -> Vec<String> {

	#[cfg(windows)]
	{
		let Raw = std::env::var("PATHEXT").unwrap_or_default();

		return ParsePathExt(&Raw);
	}

	#[cfg(not(windows))]
	{
		vec![String::from(std::env::consts::EXE_SUFFIX)]
	}
}

/// Candidate file names for `Name`: the bare name first, then each suffix,
/// with no candidate repeated.
fn Candidates(Name:&str, Suffixes:&[String]) -> Vec<String> {

	let mut Out:Vec<String> = vec![Name.to_string()];

	for Each in Suffixes {
		let Candidate = format!("{Name}{Each}");

		if !Out.contains(&Candidate) {
			Out.push(Candidate);
		}
	}

	Out
}

/// First regular file among `Names`, searched directory by directory in the
/// order `Directories` gives them.
fn Probe(Directories:&[PathBuf], Names:&[String]) -> Option<PathBuf> {

	for Directory in Directories {
		for CandidateName in Names {
			let Candidate = Directory.join(CandidateName);

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	None
}

/// Finds an executable named `Name` on `PATH`.
///
/// Probes `Name` and `Name` plus each suffix from `Suffixes` in each `PATH`
/// directory; returns the first regular file found.
fn OnPath(Name:&str) -> Option<PathBuf> {

	let Paths = std::env::var_os("PATH")?;

	let Directories:Vec<PathBuf> = std::env::split_paths(&Paths).collect();

	Probe(&Directories, &Candidates(Name, &Suffixes()))
}

/// Resolves the Node binary from the explicit path, the `Node` environment
/// value, the vendored path, then `node` on `PATH`.
fn ResolveNode(
	Explicit:Option<PathBuf>,

	EnvNode:Option<String>,

	VendoredPath:Option<PathBuf>,

	PathNode:Option<PathBuf>,
) -> Result<PathBuf, String> {

	if let Some(Each) = Explicit {
		if Each.is_file() {
			return Ok(Each);
		}

		return Err(format!("--Node {} is not a file", Each.display()));
	}

	if let Some(Each) = EnvNode {
		let Path = PathBuf::from(&Each);

		if Path.is_file() {
			return Ok(Path);
		}
	}

	if let Some(Each) = VendoredPath {
		return Ok(Each);
	}

	if let Some(Each) = PathNode {
		return Ok(Each);
	}

	Err("no node: pass --Node <file>, set Node, vendor a Node build, or \
	     install node on PATH"
		.to_string())
}

/// The Node binary to run: explicit path, `Node` env var, vendored, or `node`
/// on `PATH`.
fn Node(Explicit:Option<PathBuf>) -> Result<PathBuf, String> {

	ResolveNode(
		Explicit,

		std::env::var("Node").ok(),

		Vendored(),

		OnPath("node"),
	)
}

/// Resolves the tree directory from the explicit path, the `LandTree`
/// environment value, then `Current` when it holds `serve.js`.
fn ResolveTree(
	Explicit:Option<PathBuf>,

	EnvTree:Option<String>,

	Current:PathBuf,
) -> Result<PathBuf, String> {

	if let Some(Each) = Explicit {
		return Ok(Each);
	}

	if let Some(Each) = EnvTree {
		return Ok(PathBuf::from(Each));
	}

	if Current.join("serve.js").is_file() {
		return Ok(Current);
	}

	Err("no tree: pass --Tree <dir>, set LandTree, or run from the directory \
	     that holds serve.js"
		.to_string())
}

/// The tree directory: `--Tree`, `LandTree`, or the current directory when it
/// holds `serve.js`.
fn Tree(Explicit:Option<PathBuf>) -> Result<PathBuf, String> {

	let Current = std::env::current_dir()
		.map_err(|Cause| format!("current directory: {Cause}"))?;

	ResolveTree(Explicit, std::env::var("LandTree").ok(), Current)
}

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

	let Tree = Tree(TreeArg)?;

	let Entry = Tree.join("serve.js");

	if !Entry.is_file() {
		return Err(format!(
			"{} has no serve.js - run `Rest Server` first",

			Tree.display()
		));
	}

	let Node = Node(NodeArg)?;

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

		Err(Why) => Err(format!("could not start {}: {Why}", Node.display())),
	}
}

#[cfg(test)]
mod Tests {
	use std::path::PathBuf;

	use super::{
		Candidates,
		ParsePathExt,
		Probe,
		ResolveNode,
		ResolveTree,
		SelectVendored,
		VersionKey,
	};

	#[test]
	fn candidates_probe_the_bare_name_then_every_suffix_once() {
		let Suffixes = vec![String::from(".EXE"), String::from(".CMD")];

		assert_eq!(
			Candidates("node", &Suffixes),

			vec!["node", "node.EXE", "node.CMD"]
		);

		// An empty suffix reproduces the bare name and is not probed twice.
		let Bare = vec![String::new()];

		assert_eq!(Candidates("node", &Bare), vec!["node"]);
	}

	#[test]
	fn probe_returns_the_first_suffix_in_the_first_directory() {
		let First = tempfile::tempdir().expect("a temporary directory");

		let Second = tempfile::tempdir().expect("a temporary directory");

		std::fs::write(First.path().join("node.CMD"), b"")
			.expect("the first candidate is written");

		std::fs::write(Second.path().join("node.EXE"), b"")
			.expect("the second candidate is written");

		let Names =
			Candidates("node", &[String::from(".EXE"), String::from(".CMD")]);

		assert_eq!(
			Probe(
				&[First.path().to_path_buf(), Second.path().to_path_buf()],

				&Names
			),

			Some(First.path().join("node.CMD")),

			"the suffix order and directory order both decide the hit"
		);

		assert_eq!(
			Probe(&[Second.path().to_path_buf()], &Names),

			Some(Second.path().join("node.EXE"))
		);

		assert_eq!(
			Probe(&[First.path().to_path_buf()], &[String::from("missing")]),

			None
		);
	}

	#[test]
	fn path_ext_parses_entries_and_falls_back_when_empty() {
		assert_eq!(
			ParsePathExt(".EXE;.CMD"),

			vec![String::from(".EXE"), String::from(".CMD")]
		);

		assert_eq!(
			ParsePathExt("exe; cmd"),

			vec![String::from(".exe"), String::from(".cmd")]
		);

		assert_eq!(
			ParsePathExt(""),

			vec![
				String::from(".COM"),

				String::from(".EXE"),

				String::from(".BAT"),

				String::from(".CMD")
			]
		);

		assert_eq!(
			ParsePathExt(" ; ; "),

			vec![
				String::from(".COM"),

				String::from(".EXE"),

				String::from(".BAT"),

				String::from(".CMD")
			]
		);
	}

	#[test]
	fn version_key_orders_majors_numerically() {
		assert!(VersionKey("24") > VersionKey("9"));

		assert!(VersionKey("v10") > VersionKey("v9"));

		assert!(VersionKey("24") > VersionKey("23"));
	}

	#[test]
	fn select_vendored_picks_the_highest_version_with_a_binary() {
		let Root = tempfile::tempdir().expect("a temporary directory");

		for Version in ["9", "23", "24"] {
			let Bin = Root.path().join(Version).join("bin");

			std::fs::create_dir_all(&Bin)
				.expect("the version directory exists");

			std::fs::write(Bin.join("node"), b"").expect("the binary exists");
		}

		// A directory without a binary is ignored even when its name sorts
		// high.
		std::fs::create_dir_all(Root.path().join("99"))
			.expect("an empty version");

		assert_eq!(
			SelectVendored(Root.path(), "node"),

			Some(Root.path().join("24").join("bin").join("node"))
		);

		assert_eq!(SelectVendored(Root.path(), "missing"), None);

		assert_eq!(SelectVendored(&Root.path().join("absent"), "node"), None);
	}

	#[test]
	fn resolve_node_honours_precedence_and_rejects_bad_explicit() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		let Explicit = Dir.path().join("explicit-node");

		let Env = Dir.path().join("env-node");

		let Vendored = Dir.path().join("vendored-node");

		let PathNode = Dir.path().join("path-node");

		for Each in [&Explicit, &Env, &Vendored, &PathNode] {
			std::fs::write(Each, b"").expect("the node file is written");
		}

		assert_eq!(
			ResolveNode(
				Some(Explicit.clone()),

				Some(Env.display().to_string()),

				Some(Vendored.clone()),

				Some(PathNode.clone())
			),

			Ok(Explicit.clone())
		);

		let Missing = Dir.path().join("missing-node");

		let Error = ResolveNode(Some(Missing.clone()), None, None, None)
			.expect_err("an explicit non-file is refused");

		assert!(Error.contains("is not a file"), "{Error}");

		// A non-file `Node` value falls through to the vendored build.
		assert_eq!(
			ResolveNode(
				None,

				Some(Missing.display().to_string()),

				Some(Vendored.clone()),

				Some(PathNode.clone())
			),

			Ok(Vendored.clone())
		);

		assert_eq!(
			ResolveNode(
				None,

				None,

				Some(Vendored.clone()),

				Some(PathNode.clone())
			),

			Ok(Vendored)
		);

		assert_eq!(
			ResolveNode(None, None, None, Some(PathNode.clone())),

			Ok(PathNode)
		);

		let Error = ResolveNode(None, None, None, None)
			.expect_err("no node anywhere is refused");

		assert!(Error.contains("no node"), "{Error}");
	}

	#[test]
	fn resolve_tree_prefers_explicit_then_env_then_cwd_with_serve_js() {
		let Dir = tempfile::tempdir().expect("a temporary directory");

		let Empty = tempfile::tempdir().expect("a temporary directory");

		let WithEntry = tempfile::tempdir().expect("a temporary directory");

		std::fs::write(WithEntry.path().join("serve.js"), b"")
			.expect("serve.js is written");

		assert_eq!(
			ResolveTree(
				Some(PathBuf::from("/explicit")),

				Some(String::from("/env")),

				WithEntry.path().to_path_buf()
			),

			Ok(PathBuf::from("/explicit"))
		);

		assert_eq!(
			ResolveTree(
				None,

				Some(String::from("/env")),

				WithEntry.path().to_path_buf()
			),

			Ok(PathBuf::from("/env"))
		);

		assert_eq!(
			ResolveTree(None, None, WithEntry.path().to_path_buf()),

			Ok(WithEntry.path().to_path_buf())
		);

		let Error = ResolveTree(None, None, Empty.path().to_path_buf())
			.expect_err("a directory without serve.js is refused");

		assert!(Error.contains("no tree"), "{Error}");

		let _ = Dir;
	}
}
