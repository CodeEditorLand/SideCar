//! # Download::Support::Network::FetchNodeVersions: fetch the Node.js version index
//!
//! ## Contract
//!
//! - `Fn(<Client>) -> Result<Vec<NodeVersionInfo::NetworkNodeVersionInfo>>`: GETs `https://nodejs.org/dist/index.json`
//!   and deserializes the entries.
//!
//! ## Limits
//!
//! - A non-success status or malformed JSON is an `anyhow` error.

/// Fetches the official Node.js versions index from nodejs.org.
pub(in super::super::super) async fn Fn(
	Client:&Client,
) -> Result<Vec<NodeVersionInfo::NetworkNodeVersionInfo>> {

	info!("Fetching Node.js version index for resolving versions...");

	let Response = Client
		.get("https://nodejs.org/dist/index.json")
		.send()
		.await
		.context("Failed to send request to Node.js version index.")?;

	S!(Guard(
		Response.status().is_success(),

		anyhow!(
			"Received non-success status from Node.js index: {}",

			Response.status()
		)
	));

	Ok(Response
		.json::<Vec<NodeVersionInfo::NetworkNodeVersionInfo>>()
		.await
		.context("Failed to parse Node.js version index JSON.")?)
}

use anyhow::{Context, Result, anyhow};

use log::info;

use reqwest::Client;

use super::NodeVersionInfo;
