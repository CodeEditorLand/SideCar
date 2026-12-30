//! # Download::Logger: the coloured terminal logger
//!
//! ## Contract
//!
//! - `Fn()`: reads the log level from `LogEnvironmentVariable::Const` (defaults
//!   to `"info"`) and configures `env_logger` with a coloured `[Download]` tag
//!   and level.
//!
//! ## Limits
//!
//! - Must be called once at process start before any logging macros; panics if
//!   the logger was already initialised elsewhere.

/// Initialises the coloured terminal logger for the application.
///
/// Reads the log level from the
/// [`LogEnvironmentVariable::Const`](super::LogEnvironmentVariable::Const)
/// environment variable (defaults to `"info"`), and configures
/// [`env_logger`] with a custom format that prefixes each line with a coloured
/// `[Download]` tag and the log level. Must be called once at process start
/// before any logging macros.
///
/// ## Panics
///
/// Panics if the logger has already been initialised elsewhere in the process.
pub fn Fn() {

	let LevelText =
		Hosted::Environment::Read::String(LogEnvironmentVariable::Const)
			.unwrap_or_else(|| "info".to_string());

	let LogLevel =
		LevelText.parse::<LevelFilter>().unwrap_or(LevelFilter::Info);

	env_logger::Builder::new()
		.filter_level(LogLevel)
		.format(|Buffer, Record| {
			writeln!(
				Buffer,

				"[{}] [{}]: {}",

				"Download".red(),

				(match Record.level() {
					log::Level::Error => "ERROR".red().bold(),

					log::Level::Warn => "WARN".yellow().bold(),

					log::Level::Info => "INFO".green(),

					log::Level::Debug => "DEBUG".blue(),

					log::Level::Trace => "TRACE".magenta(),
				}),

				Record.args()
			)
		})
		.parse_default_env()
		.init();
}

use std::io::Write;

use colored::*;

use log::LevelFilter;

use super::LogEnvironmentVariable;
