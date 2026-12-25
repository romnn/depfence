# Changelog

## Unreleased

- **`cargo binstall depfence` downloads the release archive.** It did not find the archives and
  compiled from source.

- **Dependencies under a condition no build meets are ignored.** A crate declared under
  `cfg(any())`, which only pins a version in the lockfile, counted as reachable, so `forbid` reported
  `syn` for every crate that uses `serde` or `rand`.

## v0.0.2

- **First release.** `depfence check` enforces `forbid`, `restrict` and `deny-feature` rules on
  Cargo workspaces.
