//! Checks dependency-graph rules against the resolved package graph.
//!
//! The policy file groups its rules by package manager under `[tool.<name>]`.
//! Cargo is the only package manager supported so far.

mod cargo;
mod pattern;
mod policy;
mod report;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use color_eyre::eyre;

use crate::policy::Policy;

// musl's own allocator serializes every allocation and holds on to freed memory.
#[cfg(target_env = "musl")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser)]
#[command(
    version,
    about = "check dependency-graph rules against the resolved package graph"
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Check the policy against the project's dependency graph.
    Check(CheckArgs),
}

#[derive(clap::Args)]
struct CheckArgs {
    /// Path to the policy file.
    #[arg(long, default_value = "depfence.toml")]
    policy: PathBuf,
    /// Path to the root `Cargo.toml` of the workspace to check [default: `Cargo.toml` beside the
    /// policy file]
    #[arg(long)]
    manifest_path: Option<PathBuf>,
    /// Treat stale policy entries, such as allowances no crate uses, as a failure.
    #[arg(long)]
    strict: bool,
}

fn main() -> ExitCode {
    // Violated rules are a result; only a check that could not run ends in an error report.
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(report) => {
            // `anstream` drops the report's colors when stderr is not a terminal or `NO_COLOR` is
            // set, unlike returning it from `main`.
            anstream::eprintln!("Error: {report:?}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> eyre::Result<bool> {
    color_eyre::install()?;
    let Args {
        command: Command::Check(args),
    } = Args::parse();
    check(&args)
}

/// Checks the policy, prints the findings, and returns whether the check passes.
fn check(args: &CheckArgs) -> eyre::Result<bool> {
    let policy = Policy::load(&args.policy)?;

    let mut findings = Vec::new();
    if let Some(cargo) = &policy.tool.cargo {
        let manifest_path = args
            .manifest_path
            .clone()
            .unwrap_or_else(|| args.policy.with_file_name("Cargo.toml"));
        findings.extend(cargo::check(cargo, &manifest_path)?);
    }

    Ok(report::print(&findings, policy.rule_count(), args.strict))
}
