//! # CLI: the parser trees and the dispatch
//!
//! ## Contract
//!
//! - Declares the `SideCar` parser (`Root`, `Verb`, `Run`, `Version`) and the
//!   two sibling binaries' parsers (`Download`, `Serve`).
//! - `MUST` write out every command and long flag explicitly; the parser is the
//!   single definition of each command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Run::Fn`,
//!   `CLI::Download::Run::Fn`, `CLI::Serve::Run::Fn`) (mechanism: `pub mod`
//!   declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each binary's `Root` owns its
//!   clap parser, `Verb` its verb enum and `Run` its dispatcher.
//!
//! Schema index: `CLI` declares the parser trees and their dispatch.

/// The `Download` binary's parser tree.
pub mod Download;

/// The `SideCar` parser: the root that owns the `Vendor` verb.
pub mod Root;

/// The `SideCar` dispatcher.
pub mod Run;

/// The `SideCarServe` binary's parser tree.
pub mod Serve;

/// The `SideCar` verb enum.
pub mod Verb;

/// The identity the binaries were built with.
pub mod Version;
