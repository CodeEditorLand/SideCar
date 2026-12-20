//! # CLI::Download: the Download binary's parser tree
//!
//! ## Contract
//!
//! - Declares the parser (`Root`, `Verb`, `Run`).
//! - `MUST` write out every command and long flag explicitly; the parser is the
//!   single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf
//!   (`CLI::Download::Run::Fn`) (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns the clap parser,
//!   `Verb` owns the verb enum and `Run` owns the dispatcher.
//!
//! Schema index: `CLI::Download` declares the parser tree and its dispatch.

pub mod Root;

pub mod Run;

pub mod Verb;
