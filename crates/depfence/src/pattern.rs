//! Package-name patterns, each an exact name or a prefix followed by `*`.

use std::fmt;

use color_eyre::eyre;
use serde::Deserialize;

/// A pattern as the policy file spells it.
///
/// A `*` anywhere but at the end is a parse error, because it could only match nothing and leave
/// its rule silently asserting nothing.
#[derive(Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "String")]
pub(crate) enum Pattern {
    Exact(String),
    /// Every name that starts with the text before the `*`.
    Prefix(String),
}

impl Pattern {
    /// Returns whether `name` matches the pattern.
    pub(crate) fn matches(&self, name: &str) -> bool {
        match self {
            Self::Exact(exact) => name == exact,
            Self::Prefix(prefix) => name.starts_with(prefix),
        }
    }
}

impl TryFrom<String> for Pattern {
    type Error = eyre::Report;

    fn try_from(text: String) -> eyre::Result<Self> {
        match text.split_once('*') {
            None => Ok(Self::Exact(text)),
            Some((prefix, "")) => Ok(Self::Prefix(prefix.to_owned())),
            Some(_) => {
                eyre::bail!(
                    "`{text}` has a `*` before its end, where only a trailing `*` is a glob"
                )
            }
        }
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact(name) => formatter.write_str(name),
            Self::Prefix(prefix) => write!(formatter, "{prefix}*"),
        }
    }
}

/// Returns whether `name` matches any of `patterns`.
///
/// An empty list matches nothing, which is how a `restrict` rule rejects every dependent.
pub(crate) fn matches_any(patterns: &[Pattern], name: &str) -> bool {
    patterns.iter().any(|pattern| pattern.matches(name))
}

/// Parses a pattern that a test spells correctly.
#[cfg(test)]
pub(crate) fn pattern(text: &str) -> Pattern {
    Pattern::try_from(text.to_owned()).expect("a valid pattern")
}

#[cfg(test)]
mod tests {
    use googletest::prelude::*;

    use super::{Pattern, matches_any, pattern};

    #[test]
    fn matches_exact_and_prefix_patterns() {
        assert_that!(
            pattern("tree-sitter-*").matches("tree-sitter-rust"),
            eq(true)
        );
        assert_that!(pattern("tree-sitter-*").matches("tree-sitter"), eq(false));
        assert_that!(pattern("ort").matches("ort"), eq(true));
        assert_that!(pattern("ort").matches("ort-sys"), eq(false));
        assert_that!(pattern("*").matches("ort"), eq(true));
    }

    /// A `*` before the end would match no crate name, so it is refused rather than ignored.
    #[test]
    fn only_a_trailing_star_is_a_glob() {
        for text in ["*-api", "*-api*", "ap**", "e2e-*-env"] {
            let error = Pattern::try_from(text.to_owned()).map_err(|error| error.to_string());
            assert_that!(error, err(contains_substring(text)));
        }
    }

    /// A glob entry lets one rule cover a family whose membership changes, so adding a sibling
    /// crate does not require editing the policy.
    #[test]
    fn lists_accept_prefix_globs() {
        let only = ["e2e-*", "outbox-runner"].map(pattern);

        assert_that!(matches_any(&only, "e2e-billing-env"), eq(true));
        assert_that!(matches_any(&only, "outbox-runner"), eq(true));
        assert_that!(matches_any(&only, "api-service"), eq(false));
    }

    /// An empty list is how a rule rejects every dependency, so it must not behave like a glob.
    #[test]
    fn empty_list_matches_nothing() {
        assert_that!(matches_any(&[], "tree-sitter-rust"), eq(false));
    }
}
