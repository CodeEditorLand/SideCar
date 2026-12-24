//! # Download::Tests::Gitattributes: `.gitattributes` update tests

/// Creating the file is idempotent.
mod UpdateGitattributesCreatesAndIsIdempotent;

/// Only missing rules are appended.
mod UpdateGitattributesAppendsOnlyTheMissingRules;
