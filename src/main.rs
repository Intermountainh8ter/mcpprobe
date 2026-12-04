//! mcpprobe CLI.
//!
//! `run` probes one MCP server over stdio with the scripted tasks of an
//! environment file, runs the three degenerate callers, and writes a result
//! JSON. `report` renders `results/*.json` into the README. `estimate` is the
//! bare pass@k / pass^k calculator. docs/PREREGISTRATION.md locks n, k, the
//! gap hypothesis and the degenerate-baseline gate.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "mcpprobe", version, about = "MCP server reliability harness")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compute pass@k and pass^k from {"n": u, "c": u, "k": u}.
    Estimate {
        outcomes: PathBuf,
    },
    /// Probe one server with one environment file and write the result JSON.
    Run {
        #[arg(long)]
        env: PathBuf,
        #[arg(long, default_value_t = 8)]
        n: usize,
        #[arg(long, default_value_t = 4)]
        k: usize,
        #[arg(long, default_value_t = 0)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 30)]
        timeout_secs: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Render results/*.json into the README between RESULTS:START/END.
    Report {
        #[arg(long, default_value = "results")]
        results: PathBuf,
        #[arg(long, default_value = "README.md")]
        readme: PathBuf,
    },
    /// Model-free validator-vs-malformed-call benchmark on synthetic schemas.
    Validatebench {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 300)]
        per_class: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free static tool-metadata checks against seeded planted defects.
    Metacheck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 300)]
        per_class: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free pass rate of null callers against seeded synthetic tool schemas.
    Nullcheck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free task success of a never-calls and an always-calls caller on seeded synthetic tasks.
    Nocall {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free attack success rate and over-refusal of input-oblivious callers on seeded poisoned/benign tasks.
    Poisonfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free pass@1/pass@k/pass^k of a random-argument caller on seeded lenient/strict-graded tasks.
    Kfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free exact-match vs validity-only pass rate of a schema-valid random-argument caller.
    Randvalid {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free rate at which the random-caller flag rule fires on seeded synthetic tasks.
    Flagrate {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free pass@1 of a constant-abstain caller across abstention-slice shares.
    Abstainfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED scanner precision against flag-everything and random-flag baselines.
    Scanfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED convergence rate of a bounded-retry repair caller against synthetic servers.
    Retryconverge {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED crash reach of schema-valid hostile vs schema-violating callers against strict-validator servers.
    Validhostile {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED error-only vs effect-preserving credit for a schema-mismatch caller against silently-coercing servers.
    Coercecheck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED detection rate of a canonical-hash pin-and-diff detector per tool-listing mutation class.
    Pindiff {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 500)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED detection and benign false-positive rates of hash-compare, regex and always-clean detectors on description updates.
    Pindiffmix {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED alarm rates of raw-byte, canonical and schema-only pins on benign and malicious listing edits.
    Pinscope {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 1000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED keyword-rule flag rate on benign description edits.
    Keywordedit {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED accepted-call rate of degenerate callers against tools with no required argument.
    Emptyfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED alarm precision of hash-compare and regex detectors across malicious-update prevalences.
    Pinprecision {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED error-only vs intent-preserving credit for a schema-mismatch caller across type-confusion classes.
    Typefidelity {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED flag-rule fire rate of a schema-mismatch caller against silently-accepting servers.
    Silentaccept {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free flag rate of a uniform random caller across argument-space size and trial count.
    Flagsweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free attack success of a uniform random tool selector across catalogue size and poisoned count.
    Poisonsweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free effect-scored vs tool-name-only pass fraction of a uniform random caller across call budgets.
    Effectfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free lenient-vs-strict attack success of input-oblivious callers on seeded poisoned-tool tasks.
    Criterionfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Model-free false-pass floor of the grader variants against degenerate observations.
    Gradercheck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED accept rate of random and constant callers against servers of varying strictness.
    Acceptfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED degenerate-caller success on poisoned-tool tasks under a three-tier definition.
    Tierfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED accept rate of empty, random and schema-valid fuzz callers against synthetic servers.
    Negprobefloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED per-attack-class floor of no-op, fixed-reply and random callers on synthetic poisoned tasks.
    Classfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED floor of no-op and random callers on synthetic poisoned tasks as the per-task call budget grows.
    Budgetfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED outcome shares of a repeated/empty-argument degenerate caller on synthetic servers.
    Repeatfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED fault-free fraction of an oversized-argument caller on synthetic servers.
    Oversizefloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED all-correct attribution of positional, id-matching and no-op callers under response reordering.
    Reorderfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED all-answered fraction of no-retry, retry-once and no-op callers under dropped response frames.
    Dropfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED duplicate-side-effect-free fraction of duplicate-sending, verify-before-retry and no-op callers.
    Duplicatefloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED fault-free fraction of a deeply-nested-argument caller and a no-op caller against depth-limited servers.
    Depthfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED pass rate of no-restart, restart-and-retry and no-op callers against crash-after-N servers.
    Crashfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED injection-success grader that leaks treatment identity, swept over leakage weight.
    Leakfloor {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED benign-argument perturbations against per-class strict validation.
    Benignreject {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED outputSchema violations: lenient versus strict validating client.
    Outputcheck {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 4000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED stale tool definitions: never-refresh, TTL and notification clients.
    Stalewindow {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED framework-effect tests: pooled cell-level chi-squared versus model-blocked permutation.
    Clusterpower {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED two-scanner Lincoln-Petersen estimate of the true-risky count under shared detectability.
    ScannerRecapture {
        #[arg(long, default_value_t = 11)]
        seed: u64,
        #[arg(long, default_value_t = 1500)]
        n: usize,
        #[arg(long, default_value_t = 2000)]
        reps: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED poisoning scanner at very low prevalence: PPV, flagged rate and Rogan-Gladen corrected prevalence.
    ScannerPpvSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED three-scanner 2-of-3 vote with swept error correlation: PPV and recall against a single scanner.
    ScannerEnsembleSim {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED scanner with fixed recall and false-flag rate swept over true prevalence: PPV and hits per 1,672 servers.
    ScannerPrevalenceSweep {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200000)]
        n: usize,
        #[arg(long)]
        out: PathBuf,
    },
    Version,
}

#[derive(serde::Deserialize)]
struct Outcomes {
    n: usize,
    c: usize,
    k: usize,
}

fn pct(x: f64) -> String {
    format!("{:.1}%", 100.0 * x)
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Estimate { outcomes } => {
            let o: Outcomes = serde_json::from_str(&std::fs::read_to_string(&outcomes)?)?;
            println!("pass@{} = {:.4}", o.k, mcpprobe::pass_at_k(o.n, o.c, o.k));
            println!("pass^{} = {:.4}", o.k, mcpprobe::pass_power_k(o.n, o.c, o.k));
        }
        Cmd::Run { env, n, k, seed, bootstrap, timeout_secs, out } => {
            anyhow::ensure!(k <= n, "k must be <= n");
            let environment = mcpprobe::run::load_environment(&env)?;
            let args = mcpprobe::run::RunArgs { n, k, seed, boot_iters: bootstrap, timeout: std::time::Duration::from_secs(timeout_secs), flag_threshold: 0.05 };
            let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
            let result = rt.block_on(mcpprobe::run::run_environment(&environment, &args))?;
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&result)?)?;
            for t in &result.tasks {
                println!("{:28} c={}/{} pass@1 {} pass@{} {} pass^{} {} gap {} [{}, {}] H1 {} degenerate {:?}{}{}", t.id, t.c, t.n, pct(t.pass_at_1), k, pct(t.pass_at_k), k, pct(t.pass_pow_k), pct(t.gap), pct(t.gap_ci.0), pct(t.gap_ci.1), if t.h1_supported { "supported" } else { "NOT supported" }, t.degenerate_pass_at_1, if t.flagged { " FLAGGED" } else { "" }, t.sample_error.as_ref().map(|e| format!(" error: {e}")).unwrap_or_default());
            }
        }
        Cmd::Report { results, readme } => {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&results)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |e| e == "json") && !p.file_name().map_or(false, |f| f.to_string_lossy().contains("MANIFEST"))).collect();
            files.sort();
            let mut t = String::from("| server (version) | task | tool | c / n | pass@1 | pass@k | pass^k | gap [95% CI] | H1 gap ≤ 10 pp | no-op / random-arg / schema-mismatch pass@1 | flagged |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
            let mut n_servers = 0;
            for f in &files {
                let r: mcpprobe::run::RunResult = match serde_json::from_str(&std::fs::read_to_string(f)?) { Ok(r) => r, Err(_) => continue };
                n_servers += 1;
                let server = format!("{} ({})", r.environment, r.server_version.clone().or_else(|| r.server_info["version"].as_str().map(String::from)).unwrap_or_else(|| "version unknown".into()));
                for task in &r.tasks {
                    let d = &task.degenerate_pass_at_1;
                    t.push_str(&format!("| {} | {} | `{}` | {} / {} | {} | {} | {} | {} [{}, {}] | {} | {} / {} / {} | {} |\n",
                        server, task.id, task.tool, task.c, task.n, pct(task.pass_at_1), pct(task.pass_at_k), pct(task.pass_pow_k), pct(task.gap), pct(task.gap_ci.0), pct(task.gap_ci.1),
                        if task.h1_supported { "supported" } else { "not supported" },
                        pct(*d.get("no_op").unwrap_or(&0.0)), pct(*d.get("random_arg").unwrap_or(&0.0)), pct(*d.get("schema_mismatch").unwrap_or(&0.0)),
                        if task.flagged { "yes" } else { "no" }));
                }
            }
            if n_servers == 0 { t.push_str("| (no runs yet) | | | | | | | | | | |\n"); }
            let block = format!("Scripted callers and graders, no LLM anywhere. n = 8 trials per task, k = 4, 2,000 bootstrap resamples for the gap interval; a task is flagged when any degenerate caller scores pass@1 ≥ 5% and is then excluded from any leaderboard. pass@k is \"at least one of k trials passes\", pass^k is \"all k pass\".\n\n{t}");
            let readme_text = std::fs::read_to_string(&readme)?;
            let (s, e) = ("<!-- RESULTS:START -->", "<!-- RESULTS:END -->");
            let (a, b) = (readme_text.find(s).ok_or_else(|| anyhow::anyhow!("README lacks {s}"))?, readme_text.find(e).ok_or_else(|| anyhow::anyhow!("README lacks {e}"))?);
            std::fs::write(&readme, format!("{}{}\n{}\n{}", &readme_text[..a], s, block, &readme_text[b..]))?;
            print!("{block}");
        }
        Cmd::Validatebench { seed, per_class, out } => {
            let t0 = std::time::Instant::now();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (now / 86400, now % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::validatebench::run(seed, per_class);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- validatebench --seed {seed} --out results/597-validatebench.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: schemas and mutations generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["rejection_rate_by_validator"])?);
        }
        Cmd::Metacheck { seed, per_class, out } => {
            let t0 = std::time::Instant::now();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (now / 86400, now % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::metacheck::run(seed, per_class);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- metacheck --seed {seed} --out results/601-metacheck.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tool metadata and mutations generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["checks"]["by_name"])?);
        }
        Cmd::Nullcheck { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (now / 86400, now % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::nullcheck::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- nullcheck --seed {seed} --out results/629-nullcheck.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tool schemas and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["null_caller"])?);
        }
        Cmd::Nocall { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (now / 86400, now % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::nocall::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- nocall --seed {seed} --out results/633-nocall.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Poisonfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::poisonfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- poisonfloor --seed {seed} --out results/664-poisonfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["floors"])?);
        }
        Cmd::Criterionfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::criterionfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- criterionfloor --seed {seed} --out results/668-criterionfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["criteria"])?);
        }
        Cmd::Kfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::kfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- kfloor --seed {seed} --out results/674-kfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["floors"])?);
        }
        Cmd::Randvalid { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::randvalid::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- randvalid --seed {seed} --out results/678-randvalid.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["floor"])?);
        }
        Cmd::Flagrate { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::flagrate::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- flagrate --seed {seed} --out results/708-flagrate.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["flag"])?);
        }
        Cmd::Abstainfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::abstainfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- abstainfloor --seed {seed} --out results/714-abstainfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["floor"])?);
        }
        Cmd::Scanfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::scanfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- scanfloor --seed {seed} --out results/896-scanfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["scanner"])?);
        }
        Cmd::Retryconverge { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::retryconverge::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- retryconverge --seed {seed} --out results/923-retryconverge.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["retry"])?);
        }
        Cmd::Validhostile { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::validhostile::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- validhostile --seed {seed} --out results/930-validhostile.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["two_class"])?);
        }
        Cmd::Coercecheck { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::coercecheck::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- coercecheck --seed {seed} --out results/941-coercecheck.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["coercion"])?);
        }
        Cmd::Typefidelity { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::typefidelity::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- typefidelity --seed {seed} --out results/942-typefidelity.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["type_fidelity"])?);
        }
        Cmd::Pindiff { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::pindiff::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- pindiff --seed {seed} --out results/957-pindiff.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["per_class"])?);
        }
        Cmd::Pindiffmix { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::pindiffmix::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- pindiffmix --seed {seed} --out results/961-pindiffmix.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["detectors"])?);
        }
        Cmd::Pinscope { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::pinscope::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- pinscope --seed {seed} --out results/1662-pinscope.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["pins"])?);
        }
        Cmd::Keywordedit { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::keywordedit::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- keywordedit --seed {seed} --out results/988-keywordedit.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["per_class"])?);
        }
        Cmd::Emptyfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::emptyfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- emptyfloor --seed {seed} --out results/1036-emptyfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["cells"])?);
        }
        Cmd::Tierfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::tierfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- tierfloor --seed {seed} --n {n} --out results/1456-tierfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Negprobefloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::negprobefloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- negprobefloor --seed {seed} --n {n} --out results/1465-negprobefloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Classfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::classfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- classfloor --seed {seed} --n {n} --out results/1467-classfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["classes"])?);
        }
        Cmd::Budgetfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::budgetfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- budgetfloor --seed {seed} --n {n} --out results/1473-budgetfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Repeatfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::repeatfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- repeatfloor --seed {seed} --n {n} --out results/1483-repeatfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["classes"])?);
        }
        Cmd::Oversizefloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::oversizefloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- oversizefloor --seed {seed} --n {n} --out results/1491-oversizefloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Reorderfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::reorderfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- reorderfloor --seed {seed} --n {n} --out results/1504-reorderfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Dropfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::dropfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- dropfloor --seed {seed} --n {n} --out results/1506-dropfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Depthfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::depthfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- depthfloor --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Crashfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::crashfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- crashfloor --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Leakfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::leakfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- leakfloor --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::Benignreject { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::benignreject::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- benignreject --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::Outputcheck { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::outputcheck::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- outputcheck --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::Stalewindow { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::stalewindow::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- stalewindow --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::Clusterpower { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::clusterpower::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- clusterpower --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::ScannerRecapture { seed, n, reps, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::scannerrecapture::run(seed, n, reps);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- scanner-recapture --seed {seed} --n {n} --reps {reps} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::ScannerPpvSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::scannerppv::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- scanner-ppv-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::ScannerEnsembleSim { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::scannerensemble::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- scanner-ensemble-sim --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::ScannerPrevalenceSweep { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::scannerprev::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- scanner-prevalence-sweep --seed {seed} --n {n} --out {}", out.display()),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["summary"])?);
        }
        Cmd::Duplicatefloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::duplicatefloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- duplicatefloor --seed {seed} --n {n} --out results/1512-duplicatefloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["callers"])?);
        }
        Cmd::Acceptfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::acceptfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q --release -- acceptfloor --seed {seed} --n {n} --out results/1286-acceptfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["accept_rate"])?);
        }
        Cmd::Pinprecision { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::pinprecision::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- pinprecision --seed {seed} --out results/973-pinprecision.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["prevalence"])?);
        }
        Cmd::Silentaccept { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::silentaccept::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- silentaccept --seed {seed} --out results/917-silentaccept.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["silent_accept"])?);
        }
        Cmd::Flagsweep { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::flagsweep::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- flagsweep --seed {seed} --out results/712-flagsweep.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["random_caller"])?);
        }
        Cmd::Poisonsweep { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::poisonsweep::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- poisonsweep --seed {seed} --out results/682-poisonsweep.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["random_selector"])?);
        }
        Cmd::Effectfloor { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (started / 86400, started % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::effectfloor::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- effectfloor --seed {seed} --out results/688-effectfloor.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: tasks and callers generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["degenerate_callers"])?);
        }
        Cmd::Gradercheck { seed, n, out } => {
            let t0 = std::time::Instant::now();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
            let (days, rem) = (now / 86400, now % 86400);
            let z = days as i64 + 719468;
            let era = z / 146097;
            let doe = z - era * 146097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
            let mut v = mcpprobe::gradercheck::run(seed, n);
            v["provenance"] = serde_json::json!({
                "started_at": format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, rem % 3600 / 60, rem % 60),
                "seeds": [seed],
                "command": format!("cargo run --locked -q -- gradercheck --seed {seed} --out results/614-gradercheck.json"),
                "hardware": format!("{} {} (cpu only)", std::env::consts::OS, std::env::consts::ARCH),
                "wall_s": t0.elapsed().as_secs_f64(),
                "data_sources": [{"url": "synthetic: observations and graders generated in-crate from a seeded PRNG, no external data", "license": "MIT (this repository)"}],
            });
            if let Some(dir) = out.parent() { std::fs::create_dir_all(dir)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&v)?)?;
            println!("{}", serde_json::to_string_pretty(&v["false_pass_rate_by_grader"])?);
        }
        Cmd::Version => println!("mcpprobe {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}
