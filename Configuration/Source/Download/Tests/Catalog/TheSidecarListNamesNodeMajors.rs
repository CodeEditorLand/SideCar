//! # Download::Tests::Catalog::TheSidecarListNamesNodeMajors: the sidecar list names the Node majors

#[test]
fn Fn() {

	let Sidecars = GetSidecarsToFetch::Fn();

	let Majors = Sidecars.get("NODE").expect("the NODE sidecar");

	assert_eq!(Majors.first().map(String::as_str), Some("24"));

	assert!(Majors.contains(&String::from("22")));

	assert!(Majors.contains(&String::from("16")));
}

use super::super::super::Support::Layout::GetSidecarsToFetch;
