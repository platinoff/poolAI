//! One-command local gate — `cargo gate [--quick] [--test-ci]
//! [--keep-going] [--skip-deny]` (alias in `.cargo/config.toml`, bin
//! `poolai-gate`; same shape as the other `src/bin/poolai_*` tools, no new
//! framework — a cargo alias alone cannot chain steps or time them).
//!
//! Cheapest first, fail-fast by default:
//!
//! 1. `fmt`    — `cargo fmt --all -- --check` (no compile)
//! 2. `ratio`  — `cargo run --quiet --bin poolai-loc-audit --
//!    --min-ratio 0.95 --output target/gate-rust-ratio.json` (hard floor
//!    95%; stretch 96% is reported by the audit, advisory). The output is
//!    redirected into `target/` so a gate run never dirties the tracked
//!    `docs/development/rust_ratio.json`.
//! 3. `deny`   — cargo-deny per graph (policy in `deny.toml`, GSV kit
//!    shape): `cargo deny --target <triple> check licenses bans
//!    advisories` for BOTH shipping graphs, windows-gnu and linux-gnu,
//!    fail if either fails. Per-graph, never one combined run: feature
//!    unification across targets invents phantom ban errors, and a lone
//!    host-target run would silently never check the other graph. A
//!    missing cargo-deny binary is an honest `SKIP` (never a fake PASS);
//!    `--skip-deny` / `--quick` skip explicitly.
//! 4. `clippy` — `cargo clippy --all-targets -- -D warnings` (canon local
//!    gate, root package; not widened to `--workspace` here)
//! 5. `test`   — `cargo test --lib` by default. `--test-ci` replaces it
//!    with the full `cargo test-ci` alias (ml,enterprise,cloud,test-utils,
//!    job-store-sqlite,prometheus matrix) — that verdict belongs to CI /
//!    owner policy 2026-11-18 says the owner box does not run it locally;
//!    the option exists so CI or a beefier box calls the same one command.
//!    `--quick` skips the test step entirely.
//!
//! Every step is timed; the summary prints PASS/FAIL/SKIP per step and the
//! exit code is non-zero on any FAIL (2 on usage errors).
//!
//! Toolchain/env: children inherit the environment untouched — on the
//! owner box `rust-toolchain.toml` pins `stable-x86_64-pc-windows-gnu`
//! (MSYS2, `RUSTUP_TOOLCHAIN` unset); on Linux the caller exports
//! `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`. The one exception:
//! `K8S_OPENAPI_ENABLED_VERSION=1.28` (canon session env) is set for
//! children when absent, so cloud code paths compile the same way.
//! The cargo binary is `$CARGO` when cargo itself launched us.
//!
//! Windows note: `cargo gate` runs `target/debug/poolai-gate.exe`; the
//! test step relinks bins for `CARGO_BIN_EXE_*`. The outer `cargo run`
//! just built poolai-gate from the same sources, so cargo sees it fresh
//! and does not overwrite the running exe. Editing sources mid-gate can
//! still hit the Windows locked-exe linker error — rerun the gate.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

/// Parsed `cargo gate` flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct GateOptions {
    /// fmt + ratio + clippy only (no tests, no deny).
    quick: bool,
    /// Full `cargo test-ci` matrix instead of lib tests (CI verdict lane).
    test_ci: bool,
    /// Run every step even after a FAIL (default: fail-fast).
    keep_going: bool,
    /// Skip the cargo-deny step explicitly.
    skip_deny: bool,
}

fn parse_args(args: &[String]) -> Result<GateOptions, String> {
    let mut opts = GateOptions::default();
    for arg in args {
        match arg.as_str() {
            "--quick" => opts.quick = true,
            "--test-ci" => opts.test_ci = true,
            "--keep-going" => opts.keep_going = true,
            "--skip-deny" => opts.skip_deny = true,
            "--help" | "-h" => {
                println!(
                    "Usage: cargo gate [--quick] [--test-ci] [--keep-going] [--skip-deny]\n\
                     \n\
                     One-command local gate: fmt --check -> ratio (floor 95%) -> deny\n\
                     (per graph: windows-gnu + linux-gnu) -> clippy --all-targets\n\
                     -D warnings -> lib tests. --quick drops tests+deny; --test-ci swaps lib tests\n\
                     for the full cargo test-ci matrix (CI verdict lane)."
                );
                std::process::exit(0);
            }
            other => {
                return Err(format!(
                    "gate: unknown flag '{other}' — usage: cargo gate [--quick] [--test-ci] [--keep-going] [--skip-deny]"
                ))
            }
        }
    }
    if opts.quick && opts.test_ci {
        return Err("gate: --quick and --test-ci contradict (quick skips tests)".to_string());
    }
    Ok(opts)
}

/// One gate step, in execution order (cheapest / most-likely-to-fail first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Fmt,
    Ratio,
    Deny,
    Clippy,
    Test,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::Fmt => "fmt",
            Step::Ratio => "ratio",
            Step::Deny => "deny",
            Step::Clippy => "clippy",
            Step::Test => "test",
        }
    }

    fn command_line(self, opts: GateOptions) -> &'static str {
        match self {
            Step::Fmt => "cargo fmt --all -- --check",
            Step::Ratio => {
                "cargo run --bin poolai-loc-audit -- --min-ratio 0.95 (output -> target/)"
            }
            Step::Deny => {
                "cargo deny --target <windows-gnu|linux-gnu> check licenses bans advisories"
            }
            Step::Clippy => "cargo clippy --all-targets -- -D warnings",
            Step::Test => {
                if opts.test_ci {
                    "cargo test-ci (full matrix — CI verdict lane)"
                } else {
                    "cargo test --lib"
                }
            }
        }
    }
}

/// Ordered step list. Deny stays in the plan even when it will SKIP, so
/// the summary says so out loud instead of silently omitting it.
fn plan(opts: GateOptions) -> Vec<Step> {
    if opts.quick {
        vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy]
    } else {
        vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy, Step::Test]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
    Skip,
}

impl Verdict {
    fn label(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Skip => "SKIP",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct StepResult {
    step: Step,
    verdict: Verdict,
    secs: f64,
    note: String,
}

/// Overall verdict: any FAIL fails; SKIP never does.
fn overall_ok(results: &[StepResult]) -> bool {
    results.iter().all(|r| r.verdict != Verdict::Fail)
}

fn cargo_bin() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Child cargo command in the repo root, stdio inherited (real compiler /
/// test output, not a digest), canon k8s env filled in when absent.
fn cargo_command(root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(cargo_bin());
    cmd.args(args).current_dir(root);
    if std::env::var_os("K8S_OPENAPI_ENABLED_VERSION").is_none() {
        cmd.env("K8S_OPENAPI_ENABLED_VERSION", "1.28");
    }
    cmd
}

fn run_cargo(root: &Path, args: &[&str]) -> (Verdict, String) {
    match cargo_command(root, args).status() {
        Ok(status) if status.success() => (Verdict::Pass, String::new()),
        Ok(status) => (
            Verdict::Fail,
            match status.code() {
                Some(code) => format!("exit code {code}"),
                None => format!("{status}"),
            },
        ),
        Err(e) => (Verdict::Fail, format!("spawn cargo: {e}")),
    }
}

/// Shipping graphs checked by the deny step — must match `[graph]
/// targets` in `deny.toml` (windows-gnu owner box + linux-gnu CI).
const DENY_TARGETS: [&str; 2] = ["x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu"];

/// Pinned cargo-deny version (T8): deny.toml pins advisories scope
/// `unmaintained = "all"` / `unsound = "all"` because 0.22.0 narrowed
/// the defaults to `workspace`. The gate prints the installed version
/// against this pin and warns (never fails) on mismatch.
const CARGO_DENY_PIN: &str = "0.22.3";

fn deny_args(target: &str) -> Vec<String> {
    [
        "deny",
        "--target",
        target,
        "check",
        "licenses",
        "bans",
        "advisories",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Deny step: per-graph cargo-deny over `deny.toml`. Missing policy file
/// or missing cargo-deny binary => honest SKIP with the reason; any
/// graph failing fails the step (both graphs still run, so one gate
/// pass shows the whole picture).
fn run_deny(root: &Path, opts: GateOptions) -> (Verdict, String) {
    if opts.quick {
        return (Verdict::Skip, "--quick".to_string());
    }
    if opts.skip_deny {
        return (Verdict::Skip, "--skip-deny".to_string());
    }
    if !root.join("deny.toml").is_file() {
        return (Verdict::Skip, "no deny.toml in repo".to_string());
    }
    // Probe first so a missing subcommand is SKIP, not a red gate.
    match cargo_command(root, &["deny", "--version"]).output() {
        Ok(out) if out.status.success() => {
            let version = String::from_utf8_lossy(&out.stdout);
            let version = version.trim();
            println!("gate deny: {version} (pin {CARGO_DENY_PIN})");
            if !version.ends_with(CARGO_DENY_PIN) {
                println!(
                    "gate deny: WARNING cargo-deny version != pin {CARGO_DENY_PIN} \
                     (cargo install cargo-deny --version {CARGO_DENY_PIN} --locked)"
                );
            }
        }
        _ => {
            return (
                Verdict::Skip,
                "cargo-deny not installed (cargo install cargo-deny)".to_string(),
            )
        }
    }
    let mut failed: Vec<String> = Vec::new();
    for target in DENY_TARGETS {
        println!("gate deny graph {target}:");
        let args = deny_args(target);
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let (verdict, note) = run_cargo(root, &arg_refs);
        if verdict == Verdict::Fail {
            failed.push(format!("{target} ({note})"));
        }
    }
    if failed.is_empty() {
        (Verdict::Pass, format!("{} graphs ok", DENY_TARGETS.len()))
    } else {
        (Verdict::Fail, format!("failed: {}", failed.join(", ")))
    }
}

fn run_step(root: &Path, step: Step, opts: GateOptions) -> StepResult {
    let started = Instant::now();
    let (verdict, note) = match step {
        Step::Fmt => run_cargo(root, &["fmt", "--all", "--", "--check"]),
        Step::Ratio => run_cargo(
            root,
            &[
                "run",
                "--quiet",
                "--bin",
                "poolai-loc-audit",
                "--",
                "--min-ratio",
                "0.95",
                "--output",
                "target/gate-rust-ratio.json",
            ],
        ),
        Step::Deny => run_deny(root, opts),
        Step::Clippy => run_cargo(root, &["clippy", "--all-targets", "--", "-D", "warnings"]),
        Step::Test => {
            if opts.test_ci {
                run_cargo(root, &["test-ci"])
            } else {
                run_cargo(root, &["test", "--lib"])
            }
        }
    };
    StepResult {
        step,
        verdict,
        secs: started.elapsed().as_secs_f64(),
        note,
    }
}

fn run_gate(root: &Path, opts: GateOptions) -> bool {
    let steps = plan(opts);
    println!(
        "gate: {} step(s){} — fail-fast{}",
        steps.len(),
        if opts.quick { " (--quick)" } else { "" },
        if opts.keep_going {
            " off (--keep-going)"
        } else {
            ""
        }
    );
    let gate_started = Instant::now();
    let mut results: Vec<StepResult> = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        println!(
            "gate [{}/{}] {}: {}",
            i + 1,
            steps.len(),
            step.name(),
            step.command_line(opts)
        );
        let result = run_step(root, *step, opts);
        println!(
            "gate {} {} ({:.1}s){}",
            result.step.name(),
            result.verdict.label(),
            result.secs,
            if result.note.is_empty() {
                String::new()
            } else {
                format!(" — {}", result.note)
            }
        );
        let failed = result.verdict == Verdict::Fail;
        results.push(result);
        if failed && !opts.keep_going {
            let remaining = steps.len() - i - 1;
            if remaining > 0 {
                println!(
                    "gate: fail-fast — {remaining} step(s) not run (use --keep-going for the full picture)"
                );
            }
            break;
        }
    }
    let total = gate_started.elapsed().as_secs_f64();
    let ok = overall_ok(&results);
    println!("gate summary:");
    for r in &results {
        println!(
            "  {:<7} {:<4} {:>6.1}s",
            r.step.name(),
            r.verdict.label(),
            r.secs
        );
    }
    println!("gate {} in {:.1}s", if ok { "PASS" } else { "FAIL" }, total);
    ok
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(opts) => opts,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if run_gate(&root, opts) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_args_defaults_flags_and_contradiction() {
        assert_eq!(parse_args(&[]).unwrap(), GateOptions::default());
        let o = parse_args(&args(&["--test-ci", "--keep-going"])).unwrap();
        assert!(o.test_ci && o.keep_going && !o.quick);
        assert!(parse_args(&args(&["--bogus"])).is_err());
        assert!(parse_args(&args(&["--quick", "--test-ci"])).is_err());
    }

    #[test]
    fn plan_full_is_cheap_first_and_quick_drops_test() {
        assert_eq!(
            plan(GateOptions::default()),
            vec![Step::Fmt, Step::Ratio, Step::Deny, Step::Clippy, Step::Test]
        );
        let quick = plan(GateOptions {
            quick: true,
            ..Default::default()
        });
        assert!(!quick.contains(&Step::Test));
        assert!(quick.contains(&Step::Clippy));
        // Deny stays visible so the summary reports SKIP, not silence.
        assert!(quick.contains(&Step::Deny));
    }

    #[test]
    fn skip_never_fails_the_gate_but_fail_does() {
        let mk = |verdict| StepResult {
            step: Step::Deny,
            verdict,
            secs: 0.0,
            note: String::new(),
        };
        assert!(overall_ok(&[mk(Verdict::Pass), mk(Verdict::Skip)]));
        assert!(!overall_ok(&[mk(Verdict::Pass), mk(Verdict::Fail)]));
        assert!(overall_ok(&[]));
    }

    #[test]
    fn deny_checks_both_shipping_graphs_per_target() {
        assert_eq!(
            DENY_TARGETS,
            ["x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu"]
        );
        for target in DENY_TARGETS {
            assert_eq!(
                deny_args(target),
                vec![
                    "deny",
                    "--target",
                    target,
                    "check",
                    "licenses",
                    "bans",
                    "advisories"
                ]
            );
        }
    }

    #[test]
    fn deny_toml_pins_advisory_scope_all() {
        // T8: cargo-deny 0.22.0 narrowed unmaintained default
        // all -> workspace and added unsound defaulting to workspace;
        // deny.toml must pin both to "all" so transitive findings stay
        // visible on both graphs, with the tool pin recorded.
        let deny = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("deny.toml"))
            .expect("deny.toml in repo root");
        assert!(deny.contains("unmaintained = \"all\""), "{deny}");
        assert!(deny.contains("unsound = \"all\""), "{deny}");
        assert!(deny.contains(CARGO_DENY_PIN), "{deny}");
        assert_eq!(CARGO_DENY_PIN, "0.22.3");
    }

    #[test]
    fn deny_skips_without_policy_surface() {
        // A root with no deny.toml must SKIP, whatever the host has installed.
        let root = std::env::temp_dir().join(format!("poolai-gate-deny-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        let (verdict, note) = run_deny(&root, GateOptions::default());
        assert_eq!(verdict, Verdict::Skip);
        assert!(note.contains("deny.toml"), "{note}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
