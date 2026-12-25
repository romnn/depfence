# Changelog

## Unreleased

- **Breaking: a `*` anywhere but at the end of a pattern is an error.** Patterns such as `*-api` and
  `*-api*` never matched a crate, so their rules passed without checking anything.

- **Breaking: a missing or outdated `Cargo.lock` is an error.** `depfence check` wrote a new one and
  judged that graph instead of the committed one, and a later `cargo build --locked` then passed.
  A project that does not commit its lockfile runs `cargo generate-lockfile` first.

- **A violation ends in a one-line summary.** An error report about depfence itself, with a source
  location and a backtrace, followed the findings. The summary moved from stderr to stdout, and the
  exit code stays the same.

- **`cargo binstall depfence` downloads the release archive.** It did not find the archives and
  compiled from source.

- **Dependencies under a condition no build meets are ignored.** A crate declared under
  `cfg(any())`, which only pins a version in the lockfile, counted as reachable, so `forbid` reported
  `syn` for every crate that uses `serde` or `rand`.

- **A `deny-feature` violation names every package that turns the feature on.** The list was empty
  when the feature came in through `default`, a feature of the package itself or a proc-macro
  member.

## v0.0.2

- **First release.** `depfence check` enforces `forbid`, `restrict` and `deny-feature` rules on
  Cargo workspaces.
