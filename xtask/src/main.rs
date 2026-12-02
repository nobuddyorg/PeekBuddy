//! Repository automation for PeekBuddy, run as `cargo xtask <command>`.
#![forbid(unsafe_code)]

mod bench_ab;
mod bench_flags;
mod bench_trend;
mod budgets;
mod check;
mod churn;
mod contracts;
mod deps;
mod dist;
mod docs;
mod metadata;
mod perf;
mod size;
mod tracy;
mod unsafe_code;

use std::io::Write as _;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  bench-ab       same-runner A/B of the criterion benches [--base rev] [--rounds n] [--filter re]
  bench-flags    A/B of the benches built with extra RUSTFLAGS --flags <rustflags> [--rounds n] [--filter re]
  bench-trend    nightly bench medians and the rolling-median alert [--rounds n] [--history data.js]
  budgets        check (or --write) the PERFORMANCE.md table against perf/budgets.toml
  check          the local loop: fmt, prek, Linux tests, Windows clippy
  churn          run a churn profile and write its ledger (Windows) [--profile p] [--seed n] ...
  check-unsafe   every crate forbids unsafe code except the allow-list
  check-contracts  public peekbuddy-win types that own a resource have a `# Contract` section
  check-docs     the README says v1 is out; every how-to guide is in the index
  check-deps     engine crates have no GPU or UI crates; nothing uses PDH
  check-release  no Tracy in the release feature set [--features f] [--exe path]
  dist-extras    third-party licences and CycloneDX SBOM for the release
  size           binary-size gate for release exes against perf/budgets.toml
  perf           end-to-end startup and idle measurements of the release exe [--scenario s] [--ab base-exe]
  profile        --tracy [--alloc] [--role engine|viewer]: Tracy profiling build";

fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    let rest: Vec<String> = std::env::args().skip(2).collect();
    let option = rest.first().cloned();
    let result = match command.as_deref() {
        Some("bench-ab") => bench_ab::run(&rest),
        Some("bench-flags") => bench_flags::run(&rest),
        Some("bench-trend") => bench_trend::run(&rest),
        Some("budgets") => budgets::run(option.as_deref()),
        Some("check") => check::run(),
        Some("churn") => churn::run(&rest),
        Some("check-unsafe") => unsafe_code::run(),
        Some("check-contracts") => contracts::run(),
        Some("check-deps") => deps::run(),
        Some("check-docs") => docs::run(),
        Some("check-release") => tracy::check_release(&rest),
        Some("dist-extras") => dist::run(),
        Some("perf") => perf::run(&rest),
        Some("profile") => tracy::profile(&rest),
        Some("size") => size::run(&rest),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(message) => {
            let _ = writeln!(std::io::stdout(), "{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "{message}");
            ExitCode::FAILURE
        }
    }
}
