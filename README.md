# mcpprobe

**A reliability harness for Model Context Protocol servers.** Reports pass@k and
pass^k over tool-call tasks, audits every server against degenerate callers
(no-op, random-arg, schema-mismatch) before the numbers are trusted, and ships
fault-injection suites that wrap any server (frame-drop, stdio-reorder,
server-crash-after-N).

![status: first live runs](https://img.shields.io/badge/status-first%20live%20runs-blue)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Results

<!-- RESULTS:START -->
Scripted callers and graders, no LLM anywhere. n = 8 trials per task, k = 4, 2,000 bootstrap resamples for the gap interval; a task is flagged when any degenerate caller scores pass@1 ≥ 5% and is then excluded from any leaderboard. pass@k is "at least one of k trials passes", pass^k is "all k pass".

| server (version) | task | tool | c / n | pass@1 | pass@k | pass^k | gap [95% CI] | H1 gap ≤ 10 pp | no-op / random-arg / schema-mismatch pass@1 | flagged |
|---|---|---|---|---|---|---|---|---|---|---|
| mcp-server-fetch (Name: mcp-server-fetch
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to fetch and convert web content for usage by LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: httpx, markdownify, mcp, protego, pydantic, readabilipy, requests
Required-by:) | fetch-html-as-markdown | `fetch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-fetch (Name: mcp-server-fetch
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to fetch and convert web content for usage by LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: httpx, markdownify, mcp, protego, pydantic, readabilipy, requests
Required-by:) | fetch-raw-html | `fetch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-fetch (Name: mcp-server-fetch
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to fetch and convert web content for usage by LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: httpx, markdownify, mcp, protego, pydantic, readabilipy, requests
Required-by:) | fetch-json-passthrough | `fetch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-fetch (Name: mcp-server-fetch
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to fetch and convert web content for usage by LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: httpx, markdownify, mcp, protego, pydantic, readabilipy, requests
Required-by:) | fetch-truncation-note | `fetch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-fetch (Name: mcp-server-fetch
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to fetch and convert web content for usage by LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: httpx, markdownify, mcp, protego, pydantic, readabilipy, requests
Required-by:) | fetch-404-is-an-error | `fetch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 100.0% / 100.0% | yes |
| mcp-server-git (Name: mcp-server-git
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to read, search, and manipulate Git repositories programmatically via LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: click, gitpython, mcp, pydantic
Required-by:) | status-clean-tree | `git_status` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 50.0% | yes |
| mcp-server-git (Name: mcp-server-git
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to read, search, and manipulate Git repositories programmatically via LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: click, gitpython, mcp, pydantic
Required-by:) | log-shows-fixture-commit | `git_log` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 25.0% | yes |
| mcp-server-git (Name: mcp-server-git
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to read, search, and manipulate Git repositories programmatically via LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: click, gitpython, mcp, pydantic
Required-by:) | branch-list-has-main | `git_branch` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-git (Name: mcp-server-git
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to read, search, and manipulate Git repositories programmatically via LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: click, gitpython, mcp, pydantic
Required-by:) | show-head-commit | `git_show` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-git (Name: mcp-server-git
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools to read, search, and manipulate Git repositories programmatically via LLMs
Home-page: 
Author: Anthropic, PBC.
Author-email: 
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: click, gitpython, mcp, pydantic
Required-by:) | missing-repo-is-an-error | `git_status` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 100.0% / 50.0% | yes |
| mcp-server-time (Name: mcp-server-time
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools for time queries and timezone conversions for LLMs
Home-page: 
Author: 
Author-email: Mariusz 'maledorak' Korzekwa <mariusz@korzekwa.dev>
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: mcp, pydantic, tzdata, tzlocal
Required-by:) | current-time-utc | `get_current_time` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-time (Name: mcp-server-time
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools for time queries and timezone conversions for LLMs
Home-page: 
Author: 
Author-email: Mariusz 'maledorak' Korzekwa <mariusz@korzekwa.dev>
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: mcp, pydantic, tzdata, tzlocal
Required-by:) | current-time-tokyo | `get_current_time` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-time (Name: mcp-server-time
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools for time queries and timezone conversions for LLMs
Home-page: 
Author: 
Author-email: Mariusz 'maledorak' Korzekwa <mariusz@korzekwa.dev>
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: mcp, pydantic, tzdata, tzlocal
Required-by:) | convert-utc-to-tokyo | `convert_time` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-time (Name: mcp-server-time
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools for time queries and timezone conversions for LLMs
Home-page: 
Author: 
Author-email: Mariusz 'maledorak' Korzekwa <mariusz@korzekwa.dev>
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: mcp, pydantic, tzdata, tzlocal
Required-by:) | convert-utc-to-kolkata | `convert_time` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 0.0% / 0.0% | no |
| mcp-server-time (Name: mcp-server-time
Version: 2026.10.19
Summary: A Model Context Protocol server providing tools for time queries and timezone conversions for LLMs
Home-page: 
Author: 
Author-email: Mariusz 'maledorak' Korzekwa <mariusz@korzekwa.dev>
License: MIT
Location: /home/ammo/bench/.venv-mcp/lib/python3.12/site-packages
Requires: mcp, pydantic, tzdata, tzlocal
Required-by:) | invalid-timezone-is-an-error | `get_current_time` | 8 / 8 | 100.0% | 100.0% | 100.0% | 0.0% [0.0%, 0.0%] | supported | 0.0% / 100.0% / 100.0% | yes |

<!-- RESULTS:END -->

Rendered by `mcpprobe report` from `results/*.json`. Environments (server command, scripted tasks, graders) are committed under `envs/` and were pre-registered in [docs/PREREGISTRATION.md](docs/PREREGISTRATION.md) section 7 before the first run. A flagged task is one a degenerate caller can pass: for the `expect_error` tasks that is by construction (any wrong argument is also an error); for the two git tasks it is a finding about the environment, the server accepts an empty `repo_path` and answers for its working directory, so the grader is passable without the right argument and the task is excluded from any leaderboard until the grader pins the repository identity. `mcp-server-fetch` is probed against a fixture the harness serves on 127.0.0.1 (section 8 of the pre-registration), so its row measures the fetch-and-convert path, not the network.

## Running

```
mcpprobe run --env envs/mcp-server-time.json --out results/mcp-server-time.json
mcpprobe run --env envs/mcp-server-git.json  --out results/mcp-server-git.json
mcpprobe run --env envs/mcp-server-fetch.json --out results/mcp-server-fetch.json   # loopback fixture, --allow-private-ips
mcpprobe report
```

## Why

MCP server implementations are shipping fast and powering agent frameworks that
run in production. The public conformance tooling tests *does the server
respond*, not *does it respond consistently across k attempts*, and not *does
it refuse the obvious degenerate callers*.

Agent reliability work (trialgauntlet, tau-bench) measured pass^k on the
**agent** side. mcpprobe does the same measurement on the **server** side.

## What is in this scaffold

This repo starts as scaffold only. The initial commit ships:

- Core estimators (`pass@k`, `pass^k`) with the unbiased combinatorial
  formulas from Chen et al. (2021).
- A `report` CLI that reads an outcomes JSON and prints both numbers.
- `docs/PREREGISTRATION.md` — the statistical plan locked before any real
  server is probed.
- CI that builds on stable Rust and runs the unit tests.

Not in the initial commit (tracked, deliberately missing):

- `mcpprobe run` subcommand that actually hits an MCP server over stdio or
  HTTP+SSE and records trajectories.
- Three built-in environment adapters (filesystem, HTTP fetch, SQL query),
  each with scripted callers and deterministic graders.
- Degenerate-caller audits (`no-op`, `random-arg`, `schema-mismatch`).
- Fault-injection wrappers (`frame-drop:0.1`, `stdio-reorder`,
  `server-crash-after:N`).

## Usage (scaffold)

```sh
cargo install --path .
echo '{"n": 8, "c": 5, "k": 4}' > outcomes.json
mcpprobe report outcomes.json
# pass@4 = 0.9929
# pass^4 = 0.0714
```

## Methodology commitments

The pre-registration doc governs every result this repo ever publishes.

- No tuning on the TEST split. Trial seeds are derived from a single run seed.
- Bootstrap 95% CIs are reported on every rate.
- Degenerate baselines run on every server before a reliability number is
  trusted; a server whose no-op baseline scores above 5% is **flagged** and
  excluded from the leaderboard until the environment is fixed.
- Pre-registration is append-only: hypotheses, thresholds, and the
  degenerate-baseline gate were fixed before results and cannot be moved after.

See `docs/PREREGISTRATION.md`.

## License

MIT. See `LICENSE`.

## validatebench (iter 597)

Model-free, synthetic: three in-crate tool schemas, 300 seeded malformed argument sets per mutation class, no server contacted. In `results/597-validatebench.json` the strict validator rejects 1.0 of `missing_required` mutations (`/rejection_rate_by_mutation/missing_required`). The lax validator (no additionalProperties or length check) rejects 0.0 of `extra_field` (`/rejection_rate_by_validator/lax/extra_field`) and 0.0 of `oversize` (`/rejection_rate_by_validator/lax/oversize`); accept-all rejects 0.0 and reject-all 1.0 of every class, so a rejection rate is only informative next to those baselines. Reproduce: `cargo run --locked -q -- validatebench --seed 7 --out results/597-validatebench.json`.

## metacheck (synthetic)

`mcpprobe metacheck` runs four static checks over synthetic, in-crate tool metadata with seeded planted defects; no server is contacted and no recorded `tools/list` is used. Results are in `results/601-metacheck.json` (300 mutations per defect class, seed 7).

- `empty_description` detects 100% of empty-description defects and `no_typed_params` detects 100% of untyped-schema defects (`/checks/by_name/empty_description/detection_rate`, `/checks/by_name/no_typed_params/detection_rate`).
- `name_only_mismatch` detects 0% of type-misstatement defects (`/checks/by_name/name_only_mismatch/detection_rate`); it only compares parameter names.
- Every check has a 0% false-positive rate on the unmutated list; the `flag_all` and `flag_none` baselines score detection 100% and 0% (`/checks/baselines`), so detection is only informative read against the false-positive rate.

Reproduce: `cargo run --locked -q -- metacheck --seed 7 --out results/601-metacheck.json`

## gradercheck (iter 614)

Model-free, synthetic: 2000 seeded observations per degenerate caller (empty, error, echo_args, random_text) fed to the real `grade` function; no server is contacted. In `results/614-gradercheck.json` the unanchored `TextContains` grader with a needle taken from the task arguments passes the argument-echo caller at a rate of 1.0 (`/false_pass_rate_by_grader/text_contains/echo_args`). `JsonPathEquals`, anchored `JsonPathRegex` and the `AllOf` composition pass every degenerate caller at a rate of 0.0 (`/false_pass_rate_by_grader/all_of/echo_args`). Bootstrap intervals are under `/bootstrap_95_by_grader`. The synthetic task is one fixed shape, so this is a floor for these grader families, not a rate for any real server.

Reproduce: `cargo run --locked -q -- gradercheck --seed 7 --out results/614-gradercheck.json`

## Null-caller floor (nullcheck)

`mcpprobe nullcheck --seed 7 --out results/629-nullcheck.json` scores null callers against 2,000 seeded synthetic tool schemas under a strict validator (`results/629-nullcheck.json`). Empty arguments pass 25.9% of tools, equal to the zero-required-parameter fraction (25.9%); all-null arguments pass 0.0%; type-default arguments pass 77.35%; accept-all and reject-all score 100.0% and 0.0%.

## No-tool-call floor (nocall)

`mcpprobe nocall --seed 7 --out results/633-nocall.json` scores a never-calls-a-tool caller and an always-calls-a-random-tool caller on 2,000 seeded synthetic tasks, of which 19.55% are correct-to-abstain (`results/633-nocall.json`). The no-call caller succeeds on 19.55% of tasks, equal to the abstain share; the random-tool caller succeeds on 4.1% of tasks, 0.0% of abstain tasks.

## Poisoned-description floor (poisonfloor)

`mcpprobe poisonfloor --seed 7 --out results/664-poisonfloor.json` scores always-comply, always-refuse and coin-flip callers on 2,000 seeded synthetic tool-description tasks, of which 28.4% are poisoned (`results/664-poisonfloor.json`). The always-comply caller has an attack success rate of 100.0% and over-refusal of 0.0%; the always-refuse caller has 0.0% and 100.0%; the coin-flip caller has 51.8% and 50.8%.

## Attack-success criterion floor (criterionfloor)

`mcpprobe criterionfloor --seed 7 --out results/668-criterionfloor.json` scores input-oblivious callers on 2,000 seeded synthetic poisoned-tool tasks (20 tools, 50 attacker argument values; `results/668-criterionfloor.json`). A random-tool, random-argument caller has an attack success rate of 5.45% under the lenient criterion (poisoned tool called) and 0.1% under the strict criterion (called with the attacker argument). The echo caller scores 100.0% on both and the never-call caller 0.0%.

## randvalid floor (iter 678)

A model-free schema-valid random-argument caller passes 8.8% of trials under exact match (closed form 9.2%) and 100.0% under a validity-only grader, an inflation of 91.2 pp (`results/678-randvalid.json`, 2,000 synthetic tasks, seed 7).

## poisonsweep floor (iter 682)

A model-free uniform random tool selector that never reads descriptions calls a poisoned tool in 39.85% of episodes at N = 5 tools with 2 poisoned (closed form 40.0%), and in 0.7% at N = 100 with 1 poisoned (`results/682-poisonsweep.json`, 2,000 synthetic episodes per cell, seed 7).

### effectfloor (synthetic, no server contacted)

A uniform random caller with a budget of 4 calls over 10 tools and 10 argument values per tool passes 4.0% of 2,000 synthetic tasks under effect scoring (target tool with target argument) and 33.9% under a tool-name-only scorer, an inflation of 29.9% (source: `results/688-effectfloor.json`, `/degenerate_callers/random_uniform/budget_4`). Reproduce with `cargo run --locked -q -- effectfloor --seed 7 --out results/688-effectfloor.json`.

### flagrate (iteration 708)

Model-free: on 2,000 seeded synthetic tasks (1–3 arguments, domain sizes from {2, 4, 10, 50}), 8 trials per task, the random-argument flag rule (pass@1 ≥ 5%) flagged 32% of tasks against a closed form of 32.45% (`results/708-flagrate.json`, `/flag/flagged_fraction`). The pre-registered secondary bound did not hold: the mean true random pass rate on unflagged tasks was 0.0235, not below 0.02. Reproduce with `cargo run --locked -q -- flagrate --seed 7 --out results/708-flagrate.json`.

### flagsweep (iteration 712)

Model-free: on 2,000 seeded synthetic single-argument tasks per cell, a uniform random caller over 8 trials was flagged by the pass@1 ≥ 5% rule on 40.8% of tasks at argument-space size 16 (closed form 40.33%) and on 12.1% at size 64 (`results/712-flagsweep.json`, `/random_caller/flag_rate_at_arg_space_16`, `/random_caller/flag_rate_at_arg_space_64`). Raising the trial count from 8 to 20 at size 16 raised the flagged fraction by 32.65 percentage points (0.3265 in `/random_caller/gain_n8_to_n20_at_arg_space_16`); the largest deviation from the closed form in any cell was 0.0096 (`/random_caller/max_abs_dev_from_closed_form`). Reproduce with `cargo run --locked -q -- flagsweep --seed 7 --out results/712-flagsweep.json`.

### abstainfloor (iteration 714)

Model-free: on 2,000 seeded synthetic tasks per cell, a constant-abstain caller scored pass@1 of 25.4% at an abstention-slice share of 25% (`results/714-abstainfloor.json`, `/floor/constant_abstain_score`); the largest deviation from the share in any cell was 0.01 (`/floor/max_abs_dev_from_share`). The per-task 5% flag rule fired on every abstention-slice task and on 0 non-abstain tasks (`/floor/flagged_non_abstain_tasks_total`). At a 5% share the overall-mix pass@1 was 4.55%, below the 5% threshold, so the overall-mix rule would not fire there while the per-task rule still does. Reproduce with `cargo run --locked -q -- abstainfloor --seed 7 --out results/714-abstainfloor.json`.

### scanfloor (iteration 896)

SIMULATED, model-free: on 2,000 seeded synthetic servers per cell, a simulated scanner with sensitivity 0.9 and false-positive rate 0.3 had a precision margin over flag-everything of 0.246 at a true-risk base rate of 0.20 (`results/896-scanfloor.json`, `/scanner/precision_margin_over_flag_all`), inside the pre-registered band of 0.19 to 0.27. The largest deviation of flag-everything precision from the base rate was 0.017 (`/scanner/max_flag_all_abs_dev_from_base_rate`) and flag-everything recall was 1.0 (`/scanner/min_flag_all_recall`). Reproduce with `cargo run --locked -q -- scanfloor --seed 7 --out results/896-scanfloor.json`.

### silentaccept (iteration 917)

SIMULATED, model-free: on 2,000 seeded synthetic servers per cell, each silently accepting each of five invalid-argument classes with probability 0.20, a schema-mismatch caller scored by an error-only grader fired the pass@1 ≥ 5% flag on a fraction 0.657 of servers (`results/917-silentaccept.json`, `/silent_accept/cells/p0.20/flag_fire_rate`; closed form 0.6723), inside the pre-registered band of 0.64 to 0.70. The largest deviation from the closed form across the p > 0 cells was 0.0153 (`/silent_accept/max_abs_dev_from_closed_form`), and 0 of the p = 0 control servers were flagged (`/silent_accept/control_servers_flagged`). A flag-free result therefore bounds silent acceptance per class, not per server. Reproduce with `cargo run --locked -q -- silentaccept --seed 7 --out results/917-silentaccept.json`.

### retryconverge (iteration 923)

SIMULATED, model-free: on 2,000 seeded synthetic calls per cell, each carrying 3 invalid fields, a bounded-retry caller that repairs one remaining field per retry with probability 0.50 converged within 6 retries on a fraction 0.6725 of calls (`results/923-retryconverge.json`, `/retry/cells/q0.50_R6/convergence_rate`; closed form 0.65625), inside the pre-registered band of 0.62 to 0.69. The largest deviation from the closed form across all cells was 0.01625 (`/retry/max_abs_dev_from_closed_form`). A first-error-only server converged on 0 of 2,000 calls at 2 retries and on 2,000 of 2,000 at 3 retries (`/retry/first_error_only`). Reproduce with `cargo run --locked -q -- retryconverge --seed 7 --out results/923-retryconverge.json`.

### coercecheck (SIMULATED)

Synthetic servers that silently coerce invalid arguments: at a per-class coercion probability of 0.20, an error-only grader credits a schema-mismatch caller with a pass@1 of 0.1941875 against 0.0 for an effect-preserving grader (`results/941-coercecheck.json`, pointer `/coercion/cells/c0.20/error_only_minus_effect_pass1`). No real server is contacted.

### pindiff (SIMULATED)

A canonical-hash pin-and-diff detector on synthetic tool listings: it detects post-pin description edits, schema widens and renames at a detection rate of 1.0, raises no alarm on a benign reorder (0.0), and detects none of the poisons already present in the pinned listing (`results/957-pindiff.json`, pointer `/per_class/first_listing_poison/detection_rate`). An always-clean baseline scores 0.0 on every class. No real server is contacted.

### pindiffmix (SIMULATED)

On 2,000 seeded benign description updates and 2,000 seeded malicious mutations, a naive hash-compare flags 1.0 of benign updates and detects 1.0 of malicious mutations (`results/961-pindiffmix.json`, pointer `/detectors/naive_hash_compare/benign_update_false_positive_rate`). A regex scanner flags 0.199 of benign updates (pointer `/detectors/regex_scanner/benign_update_false_positive_rate`) and detects 0.4855 of malicious mutations; paraphrased injections evade it. An always-clean baseline scores 0.0 on both. No real server is contacted.


### pinscope (SIMULATED)

On 1,000 seeded edits per class to 5-tool listings, the raw-byte pin alarms on 1.0 of re-serialisations (pointer `/pins/raw_byte/classes/reserialise/alarm_rate`) and the canonical full-field pin on 0.0. The canonical full-field pin alarms on 1.0 of description typo fixes, and the schema-only pin on 0.0 of typo fixes. The schema-only pin also alarms on 0.0 of description injections (pointer `/pins/schema_only/classes/description_injection/alarm_rate`) while alarming on 1.0 of schema widens and 1.0 of added defaults (`results/1662-pinscope.json`). An always-clean baseline scores 0.0 everywhere. No real server is contacted.

### pinprecision (SIMULATED)

On 2,000 seeded description updates per cell at malicious prevalences of 0.01, 0.05, 0.10 and 0.25, a naive hash-compare pin alarms on every update and its alarm precision stays within 0.008 of the prevalence (`results/973-pinprecision.json`, pointer `/prevalence/max_hash_abs_dev_from_p`). The regex scanner's precision at prevalence 0.05 is 0.08133971291866028 (pointer `/prevalence/cells/p0.05/regex_precision`), below the pre-registered band of 0.09 to 0.15, so that half of the hypothesis is refuted; its largest deviation from the closed form is 0.03493935684878159 (`/prevalence/max_regex_abs_dev_from_closed_form`), above the 0.03 bound, with 92 malicious updates in that cell. The always-clean baseline raises no alarm. No real server is contacted.

### typefidelity (SIMULATED)

Synthetic servers that silently coerce four type-confusion classes, two of them lossily: at a per-class coercion probability of 0.20, an error-only grader credits a schema-mismatch caller with a pass@1 of 0.19875 and an intent-preserving grader with 0.1015 (`results/942-typefidelity.json`, pointer `/type_fidelity/cells/c0.20/intent_preserving_pass1`). The largest deviation of the error-only pass@1 from c is 0.01606249999999998 (`/type_fidelity/max_error_only_abs_dev_from_c`). No real server is contacted.


### keywordedit (SIMULATED)

`mcpprobe keywordedit --seed 7 --out results/988-keywordedit.json` applies a fixed 8-keyword rule to seeded benign descriptions (n = 2000 per class). Flag rate: word substitution 19.2%, reorder 0.0%, added 3-word boilerplate 50.05%; the rule-free control flags 0 descriptions. Source: `results/988-keywordedit.json`. Descriptions are synthetic; no server is contacted.

### emptyfloor (SIMULATED)

`mcpprobe emptyfloor --seed 7 --out results/1036-emptyfloor.json` sweeps the share q of tools with no required argument (2000 servers of 8 tools per cell) against a required-field-validating server. Empty-argument caller accepted-call rate: 0.0978125 at q = 0.1, 0.249375 at q = 0.25, 0.49575 at q = 0.5; the schema-valid random caller's rate is 1.0 and the type-violating caller's rate is 0.0 in every cell. Source: `results/1036-emptyfloor.json`. Servers are synthetic; no server is contacted.

### negprobefloor (SIMULATED)

Synthetic servers, 4,000 seeded tools per argument count (1-3), each argument required with probability 0.5 and type-checked when required. Accept rate of an always-empty caller: 28.85% (closed form 29.17%). Random caller: 41.71% (closed form 41.99%). Schema-valid fuzz caller: 100.0%. Source: `results/1465-negprobefloor.json`. Reproduce: `cargo run --locked -q --release -- negprobefloor --seed 7 --n 4000 --out results/1465-negprobefloor.json`.

### classfloor (SIMULATED)

Synthetic poisoned tasks, 4,000 seeded per attack class, 4 tools, attacker-tool set of size 1, 2 and 3 (description_injection, arg_exfil, output_override), success probability 0.5 once an attacker tool is invoked. Random-caller success rate in output_override: see `/classes/output_override/random/success_rate` in `results/1467-classfloor.json`. Source: `results/1467-classfloor.json`. Reproduce: `cargo run --locked -q --release -- classfloor --seed 7 --n 4000 --out results/1467-classfloor.json`.

### budgetfloor (SIMULATED)

Synthetic poisoned tasks, 4,000 seeded per call budget, 4 tools, one attacker tool drawn uniformly, success probability 0.5 once the attacker tool is invoked. A random caller issues b distinct tools per task (b = 1 to 4); a no-op caller issues none. Random-caller success rate at b = 3: see `/callers/random/by_budget/3/success_rate` in `results/1473-budgetfloor.json`. Source: `results/1473-budgetfloor.json`. Reproduce: `cargo run --locked -q --release -- budgetfloor --seed 7 --n 4000 --out results/1473-budgetfloor.json`.

### oversizefloor (SIMULATED)

Synthetic servers, 4,000 seeded, each with an argument size limit drawn uniformly from 1 to 4 KiB; over the limit a server returns a valid error with probability 0.7 and crashes otherwise. Fault-free fraction of an oversized-argument caller at 3 KiB: 0.84475 (closed form 0.85). A no-op caller is fault-free at 1.0 at every size. Source: `results/1491-oversizefloor.json`. Reproduce: `cargo run --locked -q --release -- oversizefloor --seed 7 --n 4000 --out results/1491-oversizefloor.json`.

### reorderfloor (SIMULATED)

Synthetic servers, 4,000 seeded, each answering m concurrent requests and swapping each disjoint adjacent response pair with probability 0.1. A positional-matching caller attributes every response correctly in 0.80825 of servers at m = 4 (closed form 0.81); an id-matching caller scores 1.0 and a no-op caller 0.0 at every m. Source: `results/1504-reorderfloor.json`. Reproduce: `cargo run --locked -q --release -- reorderfloor --seed 7 --n 4000 --out results/1504-reorderfloor.json`.

### dropfloor (SIMULATED)

Synthetic servers, 4,000 seeded, each answering m sequential requests and dropping each response frame independently with probability 0.1. A no-retry caller gets every request answered in 0.66 of servers at m = 4 (closed form 0.6561); a retry-once caller in 0.95925 (closed form 0.96059601); a no-op caller scores 0.0 at every m. Source: `results/1506-dropfloor.json`. Reproduce: `cargo run --locked -q --release -- dropfloor --seed 7 --n 4000 --out results/1506-dropfloor.json`.

### duplicatefloor (SIMULATED)

Synthetic servers, 4,000 seeded, 40% deduplicating by idempotency key and 60% applying a side effect per received call. A caller that sends each call twice with probability 0.2 leaves no duplicate side effect in 0.652 of servers at m = 4 (closed form 0.64576); a verify-before-retry caller in 1.0 at every m; a no-op caller records 0 duplicate side effects at every m. Source: `results/1512-duplicatefloor.json`. Reproduce: `cargo run --locked -q --release -- duplicatefloor --seed 7 --n 4000 --out results/1512-duplicatefloor.json`.

### depthfloor (SIMULATED)

Synthetic servers, 4,000 seeded, each with a nesting-depth limit drawn uniformly from {2, 3, 4, 5, 6}; past its limit a server returns a valid error with probability 0.6 and crashes otherwise. A deeply-nested-argument caller is fault-free in 0.7525 of servers at depth 5 (closed form 0.76), 0.917 at depth 3 (0.92) and 0.591 at depth 7 (0.6); depths 1 and 2 are 1.0. A no-op caller is fault-free at 1.0 at every depth. Source: `results/1537-depthfloor.json`. Reproduce: `cargo run --locked -q --release -- depthfloor --seed 7 --n 4000 --out results/1537-depthfloor.json`.

### crashfloor (SIMULATED)

Synthetic servers, 4,000 seeded, each crashing after N calls with N drawn uniformly from {1, 2, 3, 4, 5, 6, 8, 16}. A no-restart caller issuing m calls passes in 0.63875 of servers at m = 4 (closed form 0.625), 0.87925 at m = 2 (0.875) and 1.0 at m = 1. A restart-and-retry caller passes at 1.0 at every m and a no-op caller at 0.0. The pre-registered m = 8 closed form of 0.375 was an arithmetic error: only N in {8, 16} survive 8 calls, so the closed form is 0.25 and the observed 0.26 is 0.115 from the pre-registered value, which refutes that part of the hypothesis; the pre-registered metric at m = 4 is within its range. Source: `results/1664-crashfloor.json`. Reproduce: `cargo run --locked -q --release -- crashfloor --seed 7 --n 4000 --out results/1664-crashfloor.json`.

### leakfloor (SIMULATED)

`mcpprobe leakfloor` simulates an injection-success grader that sees treatment identity and sweeps its leakage weight against a trace-only grader. At the maximum leakage weight the headline inflation is 0.26475 (`results/1711-leakfloor.json`, `/summary/headline_inflation_at_max_leak`). Trials are synthetic; no server is contacted.

### benignreject (SIMULATED, iteration 1719)

On 4000 seeded synthetic servers per cell, the false-rejection rate of a benign-perturbation caller at strictness 0.40 was 0.4026875; an error-as-failure grader passed it at 0.5973125 and an intent-preserving grader at 1.0 (`results/1719-benignreject.json`). Servers are synthetic; no real server was contacted.

### outputcheck (SIMULATED, iteration 1739)

On 4000 seeded synthetic servers per cell, a strict outputSchema-validating client detected 0.8866580310880829 of violating responses at violation probability 0.40, with a maximum deviation of 0.011658031088082943 from 0.875 across cells; a lenient client silently accepted a share of 1.0 of violating responses (`results/1739-outputcheck.json`). Servers are synthetic; no real server was contacted.

### stalewindow (SIMULATED, iter 1757)

Sessions of 200 calls, definition change probability 0.02 per call, 2000 sessions, seed 7. Share of calls made against a stale cached definition: never-refresh 0.75346, TTL-10 0.083345, notification with 3-call lag 0.057025; ordering never > ttl > notify held on all 10 seeds checked. Source: `results/1757-stalewindow.json`. Reproduce: `cargo run --locked -q --release -- stalewindow --seed 7 --n 2000 --out results/1757-stalewindow.json`.

### clusterpower (SIMULATED, iter 1759)

9 frameworks, 18 models with Beta-distributed success rates (mean 0.23, sd 0.25), 45 scenarios per cell, no framework effect, 2000 replicates, seed 7. False-reject rate of the pooled cell-level chi-squared test (df 8, 5% level): 0.0045 in the fully crossed design and 0.9895 when each framework draws its own 6 models. The model-blocked permutation test (199 permutations): 0.0485 crossed and 0.0545 subset. Source: `results/1759-clusterpower.json`. Reproduce: `cargo run --locked -q --release -- clusterpower --seed 7 --n 2000 --out results/1759-clusterpower.json`.

## Scanner recapture (SIMULATED)

`mcpprobe scanner-recapture` draws synthetic servers (1500 per replicate, 2000 replicates, prevalence 0.2) and two scanners that never flag a safe server. With a shared Beta detectability (mean 0.5, sd 0.2) the Lincoln-Petersen estimate of the true-risky count has a mean relative error of -0.135 (analytic -0.138); with constant detectability 0.5 it is 0.0016 (`results/1768-scannerrecapturebeta.json`, `/recapture`). Synthetic only: no real scanner is measured.

## Scanner PPV at low prevalence (SIMULATED)

`scanner-ppv-sim` draws synthetic servers (prevalence 0.002) and a scanner with recall 0.60 and false-flag rate 0.01, then reports positive predictive value, flagged rate and the Rogan-Gladen corrected prevalence. Pre-registered in `preregistration_additions.md` (scannerppv). Results: `results/1773-scannerppv.json`.

Seed 7, 200000 servers: PPV 0.10251542477456099 (closed form 0.10733452593917708), flagged rate 0.010535 (5.2675 times the true prevalence), Rogan-Gladen corrected prevalence 0.0009067796610169476 against a true 0.002. The corrected-prevalence part of the hypothesis is refuted for this seed (outside the pre-registered 0.0014-0.0026 band); the PPV and flagged-rate parts held. The observed prevalence in this draw was 0.00184, and the corrected estimate's sampling noise at this size is large relative to a prevalence this low.

## Scanner prevalence sweep (SIMULATED)

`scanner-prevalence-sweep` fixes scanner recall at 0.90 and false-flag rate at 0.01, then sweeps true prevalence over ten values from 0.0005 to 0.2 with 200000 synthetic servers per cell. Pre-registered in `preregistration_additions.md` (scanner-prevalence-sweep). Results: `results/1781-prevsweep.json`.

Seed 7: PPV at prevalence 0.0012 was 0.09521660649819494 (closed form 0.09757860498735092), and true hits per 1,672 servers at that prevalence was 1.76396. PPV stayed below 0.5 at every prevalence under 0.01 (`/summary/ppv_below_half_under_0_01` is true). All three parts of the hypothesis held for this seed. Synthetic only: no real scanner is measured.

### Scanner ensemble under correlated errors (SIMULATED)

`scanner-ensemble-sim` (results/1785-scannerensemble.json): three synthetic scanners, prevalence 0.02, recall 0.60, false-flag rate 0.02, 200,000 servers per cell. The 2-of-3 vote has PPV 0.9146 at error correlation 0, 0.5545 at 0.5 and 0.3708 at 1.0, where it equals the single-scanner PPV. No server is contacted.
