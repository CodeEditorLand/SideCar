//! # Run::Tests::PathExtParsesEntriesAndFallsBackWhenEmpty: `PATHEXT` entries are normalised and defaulted

#[test]
fn Fn() {

	assert_eq!(
		ParsePathExt::Fn(".EXE;.CMD"),

		vec![String::from(".EXE"), String::from(".CMD")]
	);

	assert_eq!(
		ParsePathExt::Fn("exe; cmd"),

		vec![String::from(".exe"), String::from(".cmd")]
	);

	assert_eq!(
		ParsePathExt::Fn(""),

		vec![
			String::from(".COM"),

			String::from(".EXE"),

			String::from(".BAT"),

			String::from(".CMD")
		]
	);

	assert_eq!(
		ParsePathExt::Fn(" ; ; "),

		vec![
			String::from(".COM"),

			String::from(".EXE"),

			String::from(".BAT"),

			String::from(".CMD")
		]
	);
}

use super::super::Support::Path::ParsePathExt;
