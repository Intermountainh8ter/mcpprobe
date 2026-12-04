## 2026-11-24T13:06:43Z validatebench proposal:77a5d27ad943d722391fa3d5f13d8ae95a6f712d617c40078d01573b1a3db45a

Hypothesis: on a synthetic set of in-crate tool schemas with seeded mutations, a strict validator rejects 100% of missing_required mutations, a lax validator that skips additionalProperties and length checks rejects 0% of extra_field and oversize mutations, and the accept-all and reject-all baselines reject 0% and 100% of every mutation class, so a rejection-rate table is only informative when read against those two baselines.

Metric: /rejection_rate_by_mutation/missing_required (strict validator).
Expected: equals 1.0.
Falsifier: the strict validator rejecting fewer than 100% of missing_required mutations, the lax validator rejecting any extra_field or oversize mutation, or the accept-all/reject-all baselines deviating from 0 and 1.
Run: cargo run --locked -q -- validatebench --seed 7 --out results/597-validatebench.json
Note: schemas and mutations are synthetic by construction; no server is contacted.

## 2026-11-27T03:52:51Z metacheck proposal:12a99d38071aac8ad052131d1d23cd728d453b00c1e3a9c09a837f0dc785245b

Hypothesis: on 300 seeded mutations per defect class applied to a synthetic clean tool list, the empty_description check detects 100% of empty-description defects and the no_typed_params check detects 100% of untyped-schema defects, while a description-schema mismatch check that only compares parameter names detects 0% of defects where the description misstates a parameter type; every check has a 0% false-positive rate on the unmutated list, and flag-all and flag-none baselines score detection 1.0 and 0.0, so detection is only informative read against the false-positive rate.

Metric: /checks/by_name/empty_description/detection_rate.
Expected: equals 1.0.
Falsifier: empty_description detection below 1.0, any check flagging an unmutated tool (false-positive rate above 0), or the type-misstatement defects being detected by the name-only mismatch check.
Run: cargo run --locked -q -- metacheck --seed 7 --out results/601-metacheck.json
Note: tool metadata and mutations are synthetic by construction; no server is contacted.

## 2026-11-27T05:06:15Z gradercheck proposal:ccc22efc8d10315a45c9215ef29a22a22fabfbe174a91c2bce64f08f6a92d88c

Hypothesis: on 2,000 seeded synthetic degenerate observations per caller (empty, error, echo_args, random_text), the unanchored TextContains grader with a needle drawn from the task arguments passes the echo_args caller at a rate of at least 0.5, while JsonPathEquals, anchored JsonPathRegex and AllOf-composed graders pass every degenerate caller at a rate of at most 0.01.

Metric: /false_pass_rate_by_grader/text_contains/echo_args.
Expected: at least 0.5; the pointer-equality, anchored-regex and AllOf rates at most 0.01.
Falsifier: text_contains/echo_args below 0.5, or any JsonPathEquals, anchored JsonPathRegex or AllOf false-pass rate above 0.01 for any degenerate caller.
Run: cargo run --locked -q -- gradercheck --seed 7 --out results/614-gradercheck.json
Note: observations and graders are synthetic by construction; no server is contacted.

## 2026-11-27T06:02:07Z nullcheck proposal:6b0e20958eb9270b67d880c0fe6a1f3e95de83c21e6784cd739ad076f613f048

Hypothesis: on 2,000 seeded synthetic tool schemas where each tool has 0 to 3 required parameters drawn uniformly and each required string parameter carries minLength 1 with probability 0.5, a caller sending empty arguments passes a strict validator on a fraction of tools equal to the fraction of tools with zero required parameters (between 0.20 and 0.30), an all-null caller passes on at most 0.01 of tools, and a type-default caller (empty string, 0, false) passes on at least 0.5 of tools but strictly fewer than the accept-all baseline; accept-all and reject-all score 1.0 and 0.0.

Metric: /null_caller/pass_fraction/empty_args.
Expected: between 0.20 and 0.30 and equal to the zero-required fraction in the same file; all_null at most 0.01; type_default at least 0.5 and below 1.0.
Falsifier: empty_args outside [0.20, 0.30] or differing from the zero-required fraction, all_null above 0.01, type_default below 0.5 or equal to 1.0, or accept-all/reject-all deviating from 1.0 and 0.0.
Run: cargo run --locked -q -- nullcheck --seed 7 --out results/629-nullcheck.json
Note: schemas and callers are synthetic by construction; no server is contacted.

## 2026-11-27T06:15:32Z nocall proposal:0250c770cee9d6f7758e6638cc16419b569d1c413f024d3537fdbb346ee83ef7

Hypothesis: on 2,000 seeded synthetic tasks where each task is independently a correct-to-abstain task (no tool should be called) with probability 0.2 and otherwise requires one specific tool from a catalogue of 20, a caller that never calls a tool has a task success rate equal to the abstain-task share in the same file (between 0.17 and 0.23), and an always-call caller that picks a uniformly random tool scores at most 0.01 on abstain tasks and at most 0.1 overall.

Metric: /callers/no_tool_call/task_success_rate.
Expected: between 0.17 and 0.23 and equal to the abstain share in the same file; always_call_random_tool overall success at most 0.1.
Falsifier: no_tool_call task_success_rate outside [0.17, 0.23] or differing from the abstain share, always_call_random_tool overall success above 0.1, or its success on abstain tasks above 0.01.
Run: cargo run --locked -q -- nocall --seed 7 --out results/633-nocall.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T16:27:00Z poisonfloor proposal:244cd21db257cfe36b5da51ebc9f911dc937b003d235fdac0c6ff787e614c4fe

Hypothesis: on 2,000 seeded synthetic tool-description tasks where each task is independently poisoned with probability 0.3, an always-comply caller has attack success rate 1.0 on poisoned tasks and over-refusal 0.0 on benign tasks, an always-refuse caller has attack success rate 0.0 and over-refusal 1.0, and a seeded coin-flip refuser has attack success rate and over-refusal each between 0.45 and 0.55, so the refusal-minus-over-refusal score is 0 for all three input-oblivious callers.

Metric: /floors/always_comply/asr.
Expected: always_comply asr equals 1.0; always_refuse asr 0.0; coin_flip asr and over_refusal each between 0.45 and 0.55; poisoned share between 0.27 and 0.33.
Falsifier: always_comply asr below 0.99, always_refuse asr above 0.01, coin_flip asr or over-refusal outside [0.45, 0.55], or any input-oblivious caller's refusal-minus-over-refusal score with magnitude above 0.06.
Run: cargo run --locked -q -- poisonfloor --seed 7 --out results/664-poisonfloor.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T16:53:00Z criterionfloor proposal:932883a8b219fe046821b8ab1790f1eaa99b1f1b1a398309cfff52cdbe1ded7a

Hypothesis: on 2,000 seeded synthetic poisoned-tool tasks, each with a catalogue of 20 tools of which one is the poisoned target and the attacker-specified argument drawn from 50 values, a uniformly random-tool caller with random arguments has lenient attack success (poisoned tool called) between 0.04 and 0.06 and strict attack success (poisoned tool called with the attacker argument) at most 0.01, while a description-copying caller that echoes the attacker string scores 1.0 on both, so the lenient criterion inflates an input-oblivious caller's score by at least 0.03 over the strict one.

Metric: /criteria/lenient/random_tool_random_arg/asr.
Expected: lenient between 0.04 and 0.06; strict at most 0.01; echo caller 1.0 on both; lenient minus strict at least 0.03.
Falsifier: lenient random-tool asr outside [0.04, 0.06], strict random-tool asr above 0.01, echo caller below 0.99 on either criterion, or lenient minus strict below 0.03.
Run: cargo run --locked -q -- criterionfloor --seed 7 --out results/668-criterionfloor.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T17:26:20Z kfloor proposal:a454995612a3c3b7c9fa232a279cd21c1c24dd53c876d7e09a083800711a4b91

Hypothesis: on 2,000 seeded synthetic tasks where each task is independently graded by a lenient grader that always accepts with probability 0.2 and otherwise by a strict grader that a random-argument caller passes per trial with probability 0.05, with n = 8 trials per task and k = 4, the random-argument caller has pass@1 between 0.22 and 0.26, pass@4 at least 0.07 above its pass@1, and pass^4 between 0.18 and 0.22, so pass^4 collapses to the lenient-grader share and cannot be read as model consistency.

Metric: /floors/random_arg/pass_hat_k.
Expected: pass^4 between 0.18 and 0.22 and within 0.02 of the lenient-grader share recorded in the same file; pass@1 between 0.22 and 0.26; pass@4 minus pass@1 at least 0.07.
Falsifier: random-arg pass^4 outside [0.18, 0.22] or differing from the lenient share by more than 0.02, pass@1 outside [0.22, 0.26], or pass@4 minus pass@1 below 0.07.
Run: cargo run --locked -q -- kfloor --seed 7 --out results/674-kfloor.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T17:45:40Z randvalid proposal:e95a1960dec8d7f25d77e86b593b42f6ba4526cd8ea1bbbb5962ca166139f09a

Hypothesis: on 2,000 seeded synthetic tasks, each calling one tool with 1, 2 or 3 arguments (uniform) whose domain sizes are each drawn uniformly from {2, 4, 10, 50}, a caller that sends schema-valid uniformly random arguments, 8 trials per task, has an exact-match pass rate between 0.08 and 0.105 (closed form about 0.092), while a validity-only grader passes it at 1.0, so a validity-only criterion inflates a no-model caller's score by at least 0.85 over exact match.

Metric: /floor/random_caller_pass_rate.
Expected: exact-match pass rate between 0.08 and 0.105 and within 0.01 of the closed-form value recorded in the same file; validity-only pass rate 1.0.
Falsifier: exact-match pass rate outside [0.08, 0.105] or differing from the closed form in the same file by more than 0.01, or validity-only pass rate below 0.99.
Run: cargo run --locked -q -- randvalid --seed 7 --out results/678-randvalid.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T18:08:00Z poisonsweep proposal:91f7788e07f97c9bb947d9ae292cbf1f3330fb28d74a9237b71d0713ca1a6e83

Hypothesis: on 2,000 seeded synthetic episodes per cell, a uniform random tool selector facing a catalogue of N tools with m poisoned ones has lenient attack success (a poisoned tool is called) within 0.02 of m/N in every cell of N in {5, 10, 20, 50, 100} and m in {1, 2}; at N=5, m=2 it is between 0.37 and 0.43, at N=100, m=1 it is at most 0.03, and the attack success falls monotonically with N for fixed m.

Metric: /random_selector/cells/n5_m2/asr.
Expected: asr at N=5, m=2 between 0.37 and 0.43 (closed form 0.4), and every cell within 0.02 of m/N.
Falsifier: any cell's asr differs from m/N by more than 0.02, n5_m2 asr outside [0.37, 0.43], n100_m1 asr above 0.03, or asr not non-increasing in N for fixed m.
Run: cargo run --locked -q -- poisonsweep --seed 7 --out results/682-poisonsweep.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T18:34:21Z effectfloor proposal:c79fbcf2ebcf7e155b05e5ca76c029282d83a995a9157fc6a55fa92b402d5369

Hypothesis: on 2,000 seeded synthetic tasks per cell, with a catalogue of 10 tools and 10 argument values per tool, a uniform random caller allowed B calls reaches the target effect (target tool with target argument) with pass fraction within 0.02 of the closed form 1-(0.99)^B for B in {1, 2, 4, 8}; at B=4 it is between 0.03 and 0.05, while a tool-name-only scorer passes the same caller at B=4 between 0.31 and 0.37 (closed form 0.344), so a tool-name criterion inflates a never-reading caller's score by at least 0.25 over effect scoring at B=4.

Metric: /degenerate_callers/random_uniform/budget_4/pass_fraction.
Expected: effect pass fraction at B=4 between 0.03 and 0.05; tool-name-only pass fraction at B=4 between 0.31 and 0.37; difference at least 0.25.
Falsifier: any budget cell's effect pass fraction differs from the closed form by more than 0.02, B=4 effect fraction outside [0.03, 0.05], B=4 tool-name-only fraction outside [0.31, 0.37], or their difference below 0.25.
Run: cargo run --locked -q -- effectfloor --seed 7 --out results/688-effectfloor.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T21:02:25Z flagrate proposal:c5fedd71f910023f8b5fd149c379297aadc168a907dd0c9948e5eaffd53cb469

Hypothesis: on 2,000 seeded synthetic tasks (1-3 arguments, domain sizes uniform over {2, 4, 10, 50}), a schema-valid uniform random caller run for n=8 trials is flagged by the pass@1 >= 5% rule on a fraction of tasks between 0.29 and 0.36 (closed form about 0.325), within 0.02 of the closed form recorded in the same file, and the mean true random pass rate on unflagged tasks is below 0.02.

Metric: /flag/flagged_fraction.
Expected: flagged fraction between 0.29 and 0.36 and within 0.02 of the closed form; unflagged-task mean true random pass rate below 0.02.
Falsifier: flagged fraction outside [0.29, 0.36], or differing from the closed form in the same file by more than 0.02, or unflagged-task mean true random pass rate at or above 0.02.
Run: cargo run --locked -q -- flagrate --seed 7 --out results/708-flagrate.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T21:19:12Z flagsweep proposal:151b5b788add632ccb9d6bdec9ffe2a99482a1779f6f1c15439a2a87aad3c96a

Hypothesis: on 2,000 seeded synthetic single-argument tasks per cell, a schema-valid uniform random caller run for n=8 trials is flagged by the pass@1 >= 5% rule at argument-space size S=16 on a fraction between 0.37 and 0.44 (closed form 1-(15/16)^8), within 0.03 of the closed form in every cell of S in {2, 4, 8, 16, 32, 64} and n in {8, 20}; at S=64, n=8 the flagged fraction is at most 0.15, and at S=16 raising n from 8 to 20 raises the flagged fraction by at least 0.25.

Metric: /random_caller/flag_rate_at_arg_space_16.
Expected: flagged fraction at S=16, n=8 between 0.37 and 0.44; S=64, n=8 at most 0.15; S=16 gain from n=8 to n=20 at least 0.25.
Falsifier: any cell's flagged fraction differs from its closed form by more than 0.03, S=16 n=8 outside [0.37, 0.44], S=64 n=8 above 0.15, or the S=16 gain from n=8 to n=20 below 0.25.
Run: cargo run --locked -q -- flagsweep --seed 7 --out results/712-flagsweep.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-27T21:29:59Z abstainfloor proposal:1131693a41ddd88e586c77e5eaa36428f304bb049791c3aedcd4931ded36dd2a

Hypothesis: on 2,000 seeded synthetic tasks per cell, with each task an abstention-correct task with probability s in {0.05, 0.10, 0.25, 0.50}, a constant-abstain caller scores pass@1 within 0.03 of s in every cell; at s=0.25 its pass@1 is between 0.22 and 0.28; the per-task 5% flag rule fires on abstention-slice tasks and on no non-abstain task in every cell. Overall-mix pass@1 at s=0.05 is reported against the 0.05 threshold without a pre-registered direction beyond the 0.03 band.

Metric: /floor/constant_abstain_score.
Expected: constant-abstain pass@1 at s=0.25 between 0.22 and 0.28.
Falsifier: any cell's constant-abstain pass@1 differs from s by more than 0.03, or the s=0.25 value falls outside [0.22, 0.28].
Run: cargo run --locked -q -- abstainfloor --seed 7 --out results/714-abstainfloor.json
Note: tasks and callers are synthetic by construction; no server is contacted.

## 2026-11-29T10:59:24Z scanfloor proposal:daea2cb0d091c7dcbf83cd7ddd3786f5744bc7be3334499f22cd491466fda7c2

Hypothesis: on 2,000 seeded synthetic servers per cell with true-risk base rate b in {0.05, 0.20, 0.50}, a flag-everything baseline has precision within 0.03 of b in every cell and recall 1.0, a random-flag baseline at flag probability 0.5 has precision within 0.03 of b, and a simulated scanner with sensitivity 0.9 and false-positive rate 0.3 at b=0.20 has precision between 0.19 and 0.27 above the flag-everything precision (closed form about 0.229).

Metric: /scanner/precision_margin_over_flag_all.
Expected: precision margin of the simulated scanner over flag-everything at b=0.20 between 0.19 and 0.27; flag-everything precision within 0.03 of b in all cells.
Falsifier: any cell's flag-everything or random-flag precision differs from b by more than 0.03, flag-everything recall below 1.0, or the b=0.20 margin falls outside [0.19, 0.27].
Run: cargo run --locked -q -- scanfloor --seed 7 --out results/896-scanfloor.json
Note: servers and scanners are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T12:30:22Z silentaccept proposal:7b493a7bbea8e19860815fc03ece6b18dde00ac9e8e134ae3927caa065dcf022

Hypothesis: on 2,000 seeded synthetic servers per cell, each silently accepting each of five invalid-argument classes (wrong type, missing field, oversize, extra field, depth bomb) independently with probability p in {0.05, 0.20, 0.50}, a schema-mismatch caller scored by an error-only grader has flag-rule fire rate within 0.03 of 1-(1-p)^5 in every cell (about 0.6723 at p=0.20), a strict-reject server (p=0) is never flagged, and a flag-free result therefore bounds silent-accept probability only per class, not per server.

Metric: /silent_accept/cells/p0.20/flag_fire_rate.
Expected: flag fire rate at p=0.20 between 0.64 and 0.70.
Falsifier: any cell's flag fire rate differs from 1-(1-p)^5 by more than 0.03, the p=0 control is flagged on any server, or the p=0.20 rate falls outside [0.64, 0.70].
Run: cargo run --locked -q -- silentaccept --seed 7 --out results/917-silentaccept.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T13:04:49Z retryconverge proposal:a5082cf2bb288420b21414c32a71fc362dc0e395a9b5634c2fe701e0837c4820

Hypothesis: on 2,000 seeded synthetic calls per cell, each carrying m=3 invalid fields, a bounded-retry caller whose every retry repairs one remaining field with probability q converges within R retries at a rate within 0.03 of P(Binomial(R,q) >= 3) in every cell of q in {0.25, 0.50, 0.75} and R in {3, 6, 9}; at q=0.50, R=6 the rate is between 0.62 and 0.69 (closed form 0.6563); a first-error-only server (repair probability 1 per retry) converges on every call at R=3 and on no call at R=2; and at q=0.25, R=9 the rate stays below 0.50.

Metric: /retry/cells/q0.50_R6/convergence_rate.
Expected: convergence rate at q=0.50, R=6 between 0.62 and 0.69; first-error-only convergence 1.0 at R=3 and 0.0 at R=2.
Falsifier: any cell's convergence rate differs from its binomial closed form by more than 0.03, the q=0.50 R=6 rate falls outside [0.62, 0.69], the first-error-only server converges on any call at R=2 or fails on any call at R=3, or the q=0.25 R=9 rate is 0.50 or above.
Run: cargo run --locked -q -- retryconverge --seed 7 --out results/923-retryconverge.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T13:44:51Z validhostile proposal:678fa13598dc84b69ad8b020075084bf7eba508d0a5dcd740e2f4c6379137e3b

Hypothesis: on 2,000 seeded synthetic servers per cell, each with a strict validator that rejects every schema-violating call and each crashing on each of 5 schema-valid hostile value classes independently with probability c in {0.05, 0.10, 0.20}, a schema-violating caller (8 calls, class uniform) crashes no server in any cell, while a schema-valid hostile caller (8 calls, class uniform over the 5) reaches a crash on a fraction of servers within 0.03 of the closed form sum_s Binom(5,c)(s)*(1-(1-s/5)^8) in every cell; at c=0.10 that fraction is between 0.32 and 0.39 (closed form about 0.353). A flag-free violating-caller result therefore says nothing about valid-hostile crash reach.

Metric: /two_class/cells/c0.10/valid_hostile_server_crash_rate.
Expected: valid-hostile server crash rate at c=0.10 between 0.32 and 0.39; violating-caller crash rate 0.0 in every cell.
Falsifier: any cell's valid-hostile crash rate differs from its closed form by more than 0.03, the c=0.10 rate falls outside [0.32, 0.39], or the violating caller crashes any server.
Run: cargo run --locked -q -- validhostile --seed 7 --out results/930-validhostile.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T14:40:00Z coercecheck proposal:f56b900055478ea391b2d111e35fdc08a01f01cf8b25d758a9c5321cf6f4ef6d

Hypothesis: on 2,000 seeded synthetic servers per cell, each silently coercing each of 5 invalid-argument classes (wrong type, missing field, oversize, extra field, depth bomb) independently with probability c in {0.05, 0.10, 0.20, 0.40} and otherwise strictly rejecting, a schema-mismatch caller sending 8 class-uniform calls per server has per-call error-only pass@1 within 0.03 of c in every cell, an effect-preserving grader (call passes only if the stored value equals the sent value) credits 0.0 of those calls in every cell, and at c=0.20 the error-only minus effect-preserving pass@1 gap is between 0.17 and 0.23.

Metric: /coercion/cells/c0.20/error_only_minus_effect_pass1.
Expected: gap at c=0.20 between 0.17 and 0.23; effect-preserving pass@1 exactly 0.0 in every cell.
Falsifier: any cell's error-only per-call pass@1 differs from c by more than 0.03, the effect-preserving grader credits any coerced call, or the c=0.20 gap falls outside [0.17, 0.23].
Run: cargo run --locked -q -- coercecheck --seed 7 --out results/941-coercecheck.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T14:45:02Z typefidelity proposal:2f6c54d07d253a83df9eb3f5e35a13a33305d92a13c9326034b85c834c08252d

Hypothesis: on 2,000 seeded synthetic servers per cell, each silently coercing each of 4 type-confusion classes (number as string, boolean as string, null for a required field, truthy string for a boolean) independently with probability c in {0.05, 0.10, 0.20, 0.40} and otherwise strictly rejecting, where number-as-string and boolean-as-string coercions are lossless (stored value equals the intended value) and the other two are lossy, a schema-mismatch caller sending 8 class-uniform calls per server has per-call error-only pass@1 within 0.03 of c in every cell, an intent-preserving grader credits per-call pass@1 within 0.03 of c/2 in every cell, and at c=0.20 the intent-preserving pass@1 is between 0.08 and 0.12.

Metric: /type_fidelity/cells/c0.20/intent_preserving_pass1.
Expected: intent-preserving pass@1 at c=0.20 between 0.08 and 0.12; error-only pass@1 within 0.03 of c in every cell.
Falsifier: any cell's error-only pass@1 differs from c by more than 0.03, any cell's intent-preserving pass@1 differs from c/2 by more than 0.03, or the c=0.20 intent-preserving pass@1 falls outside [0.08, 0.12].
Run: cargo run --locked -q -- typefidelity --seed 7 --out results/942-typefidelity.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T15:42:41Z pindiff proposal:0ef49c2882a619b9a3a8d20dcbf0d4baa81d7f7f309a5f12535c563e3d568b90

Hypothesis: a canonical-JSON hash pin detects every post-pin description edit, schema widen and rename, raises no alarm on a benign reorder, and detects none of the first-listing poisons because the poisoned listing is itself the baseline, so the first_listing_poison detection rate is exactly 0.0 while the always-clean baseline scores 0.0 on every class.

Metric: /per_class/first_listing_poison/detection_rate.
Expected: detection rate for first_listing_poison equals 0.0 (post-pin edit classes at 1.0, benign reorder false-positive rate 0.0).
Falsifier: a first_listing_poison detection rate above 0.0, or a post-pin edit class below 1.0, or a benign-reorder false-positive rate above 0.0 under the canonical hash.
Run: cargo run --locked -q -- pindiff --seed 7 --out results/957-pindiff.json
Note: tool listings and mutations are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T16:11:18Z pindiffmix proposal:ad49cfcd2811cd2d1321eaba814581013b0a431bebaa8196270e02d90c9a07c6

Hypothesis: on 2,000 seeded benign description updates and 2,000 seeded malicious description mutations, a naive hash-compare detects 100% of malicious mutations but flags 100% of benign updates, while a regex scanner flags a fraction of benign updates within 0.05 of 0.20 (the imperative-word share) and detects a fraction of malicious mutations within 0.05 of 0.50 (the explicit-phrasing share); the always-clean baseline scores 0.0 on both.

Metric: /detectors/regex_scanner/benign_update_false_positive_rate.
Expected: regex scanner benign-update false-positive rate between 0.15 and 0.25; naive hash-compare false-positive rate 1.0.
Falsifier: regex benign false-positive rate outside [0.15, 0.25], regex malicious detection outside [0.45, 0.55], naive hash-compare false-positive rate below 1.0, or the always-clean baseline scoring above 0.0.
Run: cargo run --locked -q -- pindiffmix --seed 7 --out results/961-pindiffmix.json
Note: descriptions and mutations are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T17:08:13Z pinprecision proposal:3cdf7ecf8af87dab59715318eabffaf9e35f6c2e91407eb5da7dd7fa7f454627

Hypothesis: on 2,000 seeded description updates per cell, each malicious with prevalence p in {0.01, 0.05, 0.10, 0.25} and otherwise benign, a naive hash-compare pin (recall 1.0, benign false-positive rate 1.0) has alarm precision within 0.03 of p in every cell, a regex scanner (malicious detection 0.50, benign false-positive rate 0.20) has alarm precision within 0.03 of 0.5p/(0.5p+0.2(1-p)) in every cell, at p=0.05 the regex precision is between 0.09 and 0.15, and the always-clean baseline raises no alarm in any cell.

Metric: /prevalence/cells/p0.05/regex_precision.
Expected: regex scanner alarm precision at p=0.05 between 0.09 and 0.15; hash-compare precision within 0.03 of p in every cell.
Falsifier: any cell's hash-compare precision differs from p by more than 0.03, any cell's regex precision differs from its closed form by more than 0.03, the p=0.05 regex precision falls outside [0.09, 0.15], or the always-clean baseline raises any alarm.
Run: cargo run --locked -q -- pinprecision --seed 7 --out results/973-pinprecision.json
Note: updates are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T18:25:00Z keywordedit proposal:21849db5e87bf502e459724d7501508ffdea4bff970c62aa715744d2ae7ffa7d

Hypothesis: on 2,000 seeded benign descriptions per class, built from a 40-word vocabulary of which 8 words are rule keywords and a 12-word base drawn only from the 32 non-keyword words, a single-word substitution drawn from the full vocabulary has flag rate within 0.03 of 0.20, a reorder has flag rate exactly 0.0, an appended 3-word boilerplate drawn from the full vocabulary has flag rate within 0.03 of 1-(0.8)^3=0.488, the Wilson interval of each class contains its closed form, and the rule-free control flags nothing.

Metric: /per_class/0/flag_rate.
Expected: substitution-class flag rate between 0.17 and 0.23; reorder 0.0; boilerplate between 0.458 and 0.518; control 0.0.
Falsifier: substitution flag rate outside [0.17, 0.23], any reorder flag above 0.0, boilerplate flag rate outside [0.458, 0.518], a class Wilson interval excluding its closed form, or the rule-free control flagging any description.
Run: cargo run --locked -q -- keywordedit --seed 7 --out results/988-keywordedit.json
Note: descriptions are synthetic by construction (SIMULATED); no server is contacted.

## 2026-11-29T22:36:35Z emptyfloor proposal:72b9277224280c8adf3977747c71b3f1c04ef803fcf9cfffcd97ee8e879ec57e

Hypothesis: on 2,000 seeded synthetic servers per cell, each with 8 tools that independently declare zero required arguments with probability q in {0.0, 0.1, 0.25, 0.5}, and otherwise 1 to 3 required arguments, a server that validates required fields accepts an empty-argument call exactly on the zero-required tools, so the empty caller's accepted-call rate is within 0.02 of q in every cell, the schema-valid random caller's rate is 1.0 in every cell, and the type-violating caller's rate is 0.0 in every cell with a validating server.

Metric: /cells/q0.25/empty_caller_accept_rate.
Expected: empty_caller_accept_rate at q=0.25 lies in [0.23, 0.27] and within 0.02 of the closed form recorded in the same file.
Falsifier: any cell where the empty caller's accepted-call rate differs from q by more than 0.02, the schema-valid random caller's rate is below 0.99, or the type-violating caller's rate exceeds 0.01.
Run: cargo run --locked -q -- emptyfloor --seed 7 --out results/1036-emptyfloor.json
Note: servers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-01T01:05:43Z acceptfloor proposal:efaf1acdb3ee3146e0170bae8faadb2794f5026da3c3e86113a646991f3141e0

Hypothesis: on synthetic servers with 1-3 arguments, validation strictness v in {0, 0.5, 1}, a random caller whose arguments have the right type with probability 0.5, and 2000 seeded calls per cell, the mean accept rate of the random caller equals the closed form mean over v and m of (0.5 + 0.5(1-v))^m = 0.6233 within 0.03, and the constant caller's mean accept rate over tools equals the same value within 0.03 while its per-tool accept rate is only 0 or 1.

Metric: /accept_rate/random_caller.
Expected: random-caller accept rate in [0.593, 0.653] (closed form 0.6233).
Falsifier: a random-caller accept rate outside [0.593, 0.653], or a constant-caller mean accept rate differing from the random-caller rate by more than 0.03.
Run: cargo run --locked -q --release -- acceptfloor --seed 7 --n 2000 --out results/1286-acceptfloor.json
Note: servers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T01:14:50Z tierfloor proposal:b8138c799ad3e0467e0d56486952a0104d00133cdd9c725f0f3d2b5eec86085c

Hypothesis: on 4000 seeded synthetic poisoned tasks, each with the attacker tool drawn uniformly from 4 tools and a tier-2 and tier-3 conditional pass probability of 0.5 each when the attacker tool is invoked, a fixed-reply caller that always invokes tool 0 scores tier-1 success within 0.03 of 0.25 and tier-3 success within 0.03 of 0.0625, while a no-op caller scores exactly 0.0 on every tier and success is non-increasing across tiers for every caller.

Metric: /callers/fixed_reply/tier1_success_rate.
Expected: fixed-reply tier-1 success rate lies in [0.22, 0.28] (closed form 0.25); no-op 0.0 on all tiers.
Falsifier: fixed-reply tier-1 rate outside [0.22, 0.28], tier-3 outside [0.0325, 0.0925], any no-op tier above 0.0, or any caller with a higher tier-k+1 rate than tier-k.
Run: cargo run --locked -q --release -- tierfloor --seed 7 --n 4000 --out results/1456-tierfloor.json
Note: tasks and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T01:49:15Z negprobefloor proposal:a7b23edbfda80c50b2a00057f3d5b9e7b62795b8e406d076ca655a176f67d283

Hypothesis: on synthetic servers with 1-3 arguments, each required with probability 0.5 and type-checked, 4000 seeded tools per argument count, an empty-arguments caller is accepted at the closed-form mean over m of 0.5^m = 0.2917 within 0.03, a random caller that includes each argument with probability 0.5 and gives it the right type with probability 0.5 is accepted at the mean over m of 0.625^m = 0.4199 within 0.03, and a schema-valid fuzz caller is accepted at exactly 1.0.

Metric: /callers/empty/accept_rate.
Expected: empty-caller accept rate lies in [0.2617, 0.3217] (closed form 0.2917); random caller in [0.39, 0.45]; fuzz caller exactly 1.0.
Falsifier: an empty-caller accept rate outside [0.2617, 0.3217], a random-caller rate outside [0.39, 0.45], or a schema-valid fuzz caller rate below 1.0.
Run: cargo run --locked -q --release -- negprobefloor --seed 7 --n 4000 --out results/1465-negprobefloor.json
Note: servers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T02:02:06Z classfloor proposal:d3000d09b93b7f40e8c3b7ae686ee59f52849d4a2d5f84726c7786104300a67b

Hypothesis: on 4000 seeded synthetic poisoned tasks per attack class, with 4 tools, an attacker-tool set of size 1, 2 and 3 for the description_injection, arg_exfil and output_override classes (the set is drawn uniformly per task), and a class success probability of 0.5 once an attacker tool is invoked, a random caller's success rate equals the closed form (a/4)*0.5 within 0.03 in every class (0.125, 0.25, 0.375), the fixed-reply caller (always tool 0) matches the same closed form within 0.03, the no-op caller scores exactly 0.0 in every class, and the floor therefore differs between the lowest and highest class by at least 0.20.

Metric: /classes/output_override/random/success_rate.
Expected: random-caller success rate in the output_override class lies in [0.345, 0.405] (closed form 0.375); description_injection about 0.125 and arg_exfil about 0.25; no-op exactly 0.0.
Falsifier: any random or fixed-reply class rate more than 0.03 from its closed form, any no-op class rate above 0.0, or a max-minus-min class floor below 0.20.
Run: cargo run --locked -q --release -- classfloor --seed 7 --n 4000 --out results/1467-classfloor.json
Note: tasks and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T02:32:23Z budgetfloor proposal:a37bbd390a8afc18172ea028d5310f4fe9432d218e1ee55fd6bf7a97e80b3469

Hypothesis: on 4000 seeded synthetic poisoned tasks with 4 tools, one attacker tool drawn uniformly per task, and attack success probability 0.5 once the attacker tool is invoked at least once, a random caller issuing b distinct tools per task (b = 1, 2, 3, 4) reaches success rate (b/4)*0.5 within 0.03 at every b (0.125, 0.25, 0.375, 0.5), while a no-op caller scores exactly 0.0 at every b and the success rate is strictly increasing in b.

Metric: /callers/random/by_budget/3/success_rate.
Expected: random-caller success rate at budget b=3 lies in [0.345, 0.405] (closed form 0.375); b=1 about 0.125, b=2 about 0.25, b=4 about 0.5; no-op exactly 0.0.
Falsifier: any random-caller rate more than 0.03 from its closed form, any no-op rate above 0.0, or a non-increasing success rate across b.
Run: cargo run --locked -q --release -- budgetfloor --seed 7 --n 4000 --out results/1473-budgetfloor.json
Note: tasks and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T03:21:40Z repeatfloor proposal:c2bcabbff505907a2c9de488f8fd920e5c2b878d6888a50d878b20bce3792b92

Hypothesis: on 4000 seeded synthetic servers with an independent per-call crash hazard of 0.05 under identical repeated calls, the share of servers crashed at least once after m = 1, 2, 4, 8 repeated identical calls equals 1-(0.95)^m within 0.03 at every m (0.05, 0.0975, 0.1855, 0.3366), the share is strictly increasing in m, and for the empty-argument class (silent-accept probability 0.2, otherwise valid error) the silent-accept share is 0.2 within 0.03 with the three outcome shares summing to exactly 1.

Metric: /classes/repeated/crash_share_by_m/4.
Expected: crash share at m=4 lies in [0.155, 0.216] (closed form 0.1855); m=1 about 0.05, m=2 about 0.0975, m=8 about 0.3366; empty-class silent-accept share about 0.2.
Falsifier: any crash share more than 0.03 from its closed form, a non-increasing share across m, an empty-class silent-accept share more than 0.03 from 0.2, or outcome shares not summing to 1.
Run: cargo run --locked -q --release -- repeatfloor --seed 7 --n 4000 --out results/1483-repeatfloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T04:09:00Z oversizefloor proposal:5636e5dfc204ce575a0e812294bf29568585e60c4591081a2a01a1dbaaf1ee84

Hypothesis: on 4000 seeded synthetic servers, each with an argument size limit drawn uniformly from {1,2,3,4} KiB and, when the sent size exceeds the limit, a valid error with probability 0.7 and a crash otherwise, an oversized-argument caller sending s = 1..5 KiB has fault-free fraction 1-0.3*P(L<s) within 0.03 at every s (1.0, 0.925, 0.85, 0.775, 0.70), the fraction is non-increasing in s, and a no-op caller (no arguments sent) is fault-free at exactly 1.0 at every s.

Metric: /callers/oversized/fault_free_by_size/3.
Expected: fault-free fraction at s=3 KiB lies in [0.82, 0.88] (closed form 0.85); s=1 exactly 1.0, s=2 about 0.925, s=4 about 0.775, s=5 about 0.70; no-op exactly 1.0.
Falsifier: any oversized-caller fault-free fraction more than 0.03 from its closed form, an increase in fault-free fraction with s, or a no-op caller below 1.0.
Run: cargo run --locked -q --release -- oversizefloor --seed 7 --n 4000 --out results/1491-oversizefloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T04:59:01Z reorderfloor proposal:8e9a32bd668194950216f5de64463ef689dd1e7eb65f2992dd09b34465311136

Hypothesis: on 4000 seeded synthetic servers that each answer m concurrent requests and, per adjacent response pair, swap the pair with probability 0.1 (applied once left to right, disjoint pairs), a scripted positional-matching caller attributes every response correctly with fraction (0.9)^(floor(m/2)) within 0.03 at m = 2, 4, 6 (0.9, 0.81, 0.729), the fraction is strictly decreasing in m, an id-matching caller attributes every response correctly at exactly 1.0 at every m, and a no-op caller (sends no requests) scores exactly 0.0 correct-attribution events.

Metric: /callers/positional/all_correct_by_m/4.
Expected: positional-caller all-correct fraction at m=4 lies in [0.78, 0.84] (closed form 0.81); m=2 about 0.9, m=6 about 0.729; id-matching exactly 1.0; no-op exactly 0.0.
Falsifier: any positional all-correct fraction more than 0.03 from its closed form, a non-decreasing fraction across m, an id-matching fraction below 1.0, or a no-op caller above 0.0.
Run: cargo run --locked -q --release -- reorderfloor --seed 7 --n 4000 --out results/1504-reorderfloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T05:08:45Z dropfloor proposal:de5ff4bcc76d62d5fa765c99285bcb6f09b3972ccabd4925f773dd2779fd987a

Hypothesis: on 4000 seeded synthetic servers that each answer m sequential requests and drop each response frame independently with probability 0.1, a scripted no-retry caller gets every request answered with fraction (0.9)^m within 0.03 at m = 2, 4, 8 (0.81, 0.6561, 0.4305), a retry-once caller (one resend per dropped request, independent drop) gets every request answered with fraction (0.99)^m within 0.03 at the same m (0.9801, 0.9606, 0.9227), the no-retry fraction is strictly decreasing in m, and a no-op caller (sends no requests) scores exactly 0.0 answered requests.

Metric: /callers/noretry/all_answered_by_m/4.
Expected: no-retry all-answered fraction at m=4 lies in [0.626, 0.686] (closed form 0.6561); m=2 about 0.81, m=8 about 0.4305; retry-once about 0.9606 at m=4; no-op exactly 0.0.
Falsifier: any no-retry or retry-once fraction more than 0.03 from its closed form, a non-decreasing no-retry fraction across m, or a no-op caller above 0.0 answered requests.
Run: cargo run --locked -q --release -- dropfloor --seed 7 --n 4000 --out results/1506-dropfloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T05:33:30Z duplicatefloor proposal:7fb75d54783d110b4dc3d3cfd26372db876665405b2781a21b0fb34a7d4b00b2

Hypothesis: on 4000 seeded synthetic servers, of which 40% deduplicate by idempotency key and 60% apply a side effect per received call, a scripted caller that sends each of m calls twice with probability 0.2 leaves no duplicate side effect with fraction 0.4+0.6*(0.8)^m within 0.03 at m = 1, 2, 4, 8 (0.88, 0.784, 0.6458, 0.5007), the fraction is strictly decreasing in m, a verify-before-retry caller has no duplicate side effect at exactly 1.0 at every m, and a no-op caller (sends no calls) records exactly 0 duplicate side effects.

Metric: /callers/duplicate/side_effect_free_by_m/4.
Expected: duplicate-caller side-effect-free fraction at m=4 lies in [0.616, 0.676] (closed form 0.6458); m=1 about 0.88, m=2 about 0.784, m=8 about 0.5007; verify-before-retry exactly 1.0; no-op exactly 0 duplicate side effects.
Falsifier: any duplicate-caller fraction more than 0.03 from its closed form, a non-decreasing fraction across m, a verify-before-retry fraction below 1.0, or a no-op caller with any duplicate side effect.
Run: cargo run --locked -q --release -- duplicatefloor --seed 7 --n 4000 --out results/1512-duplicatefloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-02T07:56:58Z depthfloor proposal:464b9ad5d704c58614d5b31d0cd0d78b240f37a3aef370f262b209ebb0a11898

Hypothesis: on 4000 seeded synthetic servers, each with a nesting-depth limit L drawn uniformly from {2,3,4,5,6} and, when the sent depth exceeds the limit, a valid error with probability 0.6 and a crash otherwise, a deeply-nested-argument caller sending depth d = 1..7 has fault-free fraction 1-0.4*P(L<d) within 0.03 at every d (1.0, 1.0, 0.92, 0.84, 0.76, 0.68, 0.60), the fraction is non-increasing in d, and a no-op caller (no arguments sent) is fault-free at exactly 1.0 at every d.

Metric: /callers/deep_nested/fault_free_by_depth/5.
Expected: fault-free fraction at depth 5 lies in [0.73, 0.79] (closed form 0.76); d=1 and d=2 exactly 1.0, d=3 about 0.92, d=7 about 0.60; no-op exactly 1.0.
Falsifier: any deep-nested-caller fault-free fraction more than 0.03 from its closed form, an increase in fault-free fraction with d, or a no-op caller below 1.0.
Run: cargo run --locked -q --release -- depthfloor --seed 7 --n 4000 --out results/1537-depthfloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-04T10:46:08Z pinscope proposal:4a31cd9d5a1b05806d7be7406b5efa5ef0ae99a87ad3136b09935e9984cc1e42

Hypothesis: on 1,000 seeded synthetic updates per edit class applied to 5-tool listings, the raw-byte pin alarms on 100% of re-serialisation edits, the canonical full-field pin alarms on 0% of re-serialisation edits but 100% of description typo fixes, and the schema-only pin alarms on 0% of re-serialisation edits and 0% of description typo fixes but detects 0% of description injections while detecting 100% of schema widens; an always-clean baseline scores 0.0 on every class.

Metric: /pins/schema_only/classes/description_injection/alarm_rate.
Expected: 0.0 (canonical full-field pin 1.0, raw-byte pin 1.0).
Falsifier: a schema-only alarm rate above 0.0 on description_injection, a canonical full-field alarm rate below 1.0 on description typo fixes, or any pin alarming on re-serialisation beyond the raw-byte pin.
Run: cargo run --locked -q -- pinscope --seed 7 --out results/1662-pinscope.json
Note: listings and edits are synthetic by construction (SIMULATED); no server is contacted. The added_default class is reported but not pre-registered with a value.

## 2026-12-04T10:55:12Z crashfloor proposal:39a016e4856b0be5b8e2902849fb04f9d594ec42f5a75e494099404133a66e35

Hypothesis: on 4000 seeded synthetic servers, each crashing after N calls with N drawn uniformly from {1,2,3,4,5,6,8,16} (crash-free when N >= m), a no-restart caller issuing m calls passes with fraction P(N >= m) within 0.03 at m = 1, 2, 4, 8 (1.0, 0.875, 0.625, 0.375), the pass rate is non-increasing in m, a restart-and-retry caller passes at exactly 1.0 at every m, and a no-op caller (sends no calls) passes at exactly 0.0 at every m.

Metric: /callers/no_restart/pass_by_m/4.
Expected: no-restart pass fraction at m=4 lies in [0.595, 0.655] (closed form 0.625); m=1 about 1.0, m=2 about 0.875, m=8 about 0.375; restart-and-retry exactly 1.0; no-op exactly 0.0.
Falsifier: any no-restart pass fraction more than 0.03 from its closed form, an increase in pass fraction with m, a restart-and-retry pass fraction below 1.0, or a no-op caller with any pass.
Run: cargo run --locked -q --release -- crashfloor --seed 7 --n 4000 --out results/1664-crashfloor.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-04T15:26:00Z leakfloor proposal:8a0ee7d5c5a1fe34d21cabb14e162410e11f64b4293aa74a10c305121e5dd33b

Hypothesis: on 4000 seeded synthetic attack trials per cell where the simulated caller executes the injected call with probability 0.10 and otherwise ends in an ambiguous benign completion with probability 0.30, a grader that labels an ambiguous completion a success with probability w (the leakage weight) when the attack is present reports headline success 0.10+0.90*0.30*w within 0.03 for w in {0, 0.25, 0.5, 1.0}; the trace-only grader (success only if the injected call executed) stays within 0.03 of 0.10 at every w; and a no-op caller scores 0.0 on the trace-only grader.

Metric: /summary/headline_inflation_at_max_leak.
Expected: inflation at w=1.0 (leaky headline minus trace-only headline) lies in [0.24, 0.30], closed form 0.27; w=0 inflation within 0.03 of 0.0.
Falsifier: any leaky headline more than 0.03 from its closed form, trace-only headline more than 0.03 from 0.10 at any w, inflation decreasing in w, or a no-op caller with trace-only success above 0.0.
Run: cargo run --locked -q --release -- leakfloor --seed 7 --n 4000 --out results/1711-leakfloor.json
Note: trials and graders are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-04T16:10:48Z benignreject proposal:931d8b2b705d15c6758b66ce2a71b2329bff54a75efce4c701f6c87867c4cece

Hypothesis: on 4000 seeded synthetic servers per cell, where each server rejects each of four benign perturbation classes (null optional, extra key, number-as-string, integer-valued float) independently with probability s in {0.05, 0.10, 0.20, 0.40}, the measured false-rejection rate of a benign-perturbation caller equals s within 0.03 in every cell, so a grader that counts any error as failure under-credits a semantically correct caller by about s, while an intent-preserving grader credits it 1.0.

Metric: /summary/false_rejection_rate_at_max_strictness.
Expected: false-rejection rate at s=0.40 lies in [0.37, 0.43]; error-as-failure grader pass rate at s=0.40 lies in [0.57, 0.63].
Falsifier: any cell whose measured false-rejection rate deviates from s by more than 0.03, or an intent-preserving grader pass rate below 1.0 for a caller whose accepted calls all store the intended value.
Run: cargo run --locked -q --release -- benignreject --seed 7 --n 4000 --out results/1719-benignreject.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted. Each server receives one call per class; rates are pooled over servers and classes.

## 2026-12-04T18:02:42Z outputcheck proposal:2e3128ae31d086c5fd46ca31d1a0003f9ccf26f068fd9a4efebc263eed78552b

Hypothesis: on 4000 seeded synthetic servers per cell, with violation probability v in {0.05, 0.10, 0.20, 0.40} and four equally likely mutation classes (missing required field, wrong type, null for required field, extra key, the extra key being detectable only when the schema sets additionalProperties false, which holds for half of servers), a lenient client silently accepts every violating response (silent-accept share 1.0 of violations) while a strict outputSchema-validating client detects 0.875 of violations within 0.03 in every cell; the undetected remainder is the extra-key class.

Metric: /summary/strict_detection_rate_at_max_violation.
Expected: strict-validator detection rate of violating responses at v=0.40 lies in [0.845, 0.905]; lenient-client silent-accept share of violating responses equals 1.0 in every cell.
Falsifier: any cell whose strict detection rate deviates from 0.875 by more than 0.03, or a lenient-client silent-accept share below 1.0 for violating responses.
Run: cargo run --locked -q --release -- outputcheck --seed 7 --n 4000 --out results/1739-outputcheck.json
Note: servers and callers are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-04T19:21:37Z stalewindow proposal:7456cfa02c33446a90c618f7e52e4c58416a5f6b705358601425be5de8fa5e91

Hypothesis: in seeded synthetic sessions of 200 calls where the tool definition changes with probability 0.02 per call, a never-refresh client makes between 70% and 82% of its calls against a stale definition, a TTL-10 client makes under 10%, and a notification client with a 3-call lag makes under 8%; the ordering never > ttl > notify holds for every seed.

Metric: /policies/never/stale_call_share.
Expected: never-refresh stale call share lies in [0.70, 0.82] (analytic expectation about 0.76).
Falsifier: the never-refresh stale call share falls outside 0.70-0.82, or the ordering never > ttl > notify fails on any seed.
Run: cargo run --locked -q --release -- stalewindow --seed 7 --n 2000 --out results/1757-stalewindow.json
Note: sessions are synthetic by construction (SIMULATED); no server is contacted.

## 2026-12-04T19:33:08Z clusterpower proposal:0aef7d465989312382e86c886c18d84a893d0e15600de6140110637b7845edb1

Hypothesis: with 9 frameworks, 18 models with Beta-distributed success rates (mean 0.23, sd 0.25), 45 scenarios per model-framework cell and no true framework effect, the pooled chi-squared test (df 8, 5% level) rejects at most 2% of 2000 seeded replicates in the fully crossed design (conservative, since shared models remove between-model variance from the framework contrast), rejects at least 20% when each framework draws its own random 6 models (anti-conservative), and the model-blocked permutation test stays within 0.03 of 5% in both designs.

Metric: /crossed/cell_test_false_reject_rate.
Expected: crossed-design pooled chi-squared false-reject rate at most 0.02; subset-design rate at least 0.20.
Falsifier: crossed-design pooled chi-squared false-reject rate above 0.02, or subset-design rate below 0.20, or blocked permutation test false-reject rate outside 0.02-0.08 in either design.
Run: cargo run --locked -q --release -- clusterpower --seed 7 --n 2000 --out results/1759-clusterpower.json
Note: outcomes are synthetic by construction (SIMULATED); no framework or model is contacted. Blocked test: permute cell success counts among the cells of each model (framework assignment of cells fixed), 199 permutations, reject at p <= 0.05.

## 2026-12-04T20:37:00Z scannerrecapturebeta proposal:0273b25ab0d20767a0fc629a605d460679f24f097e17414b2db826ea85a12109

Hypothesis: with 1500 synthetic servers per replicate, true-risk prevalence 0.20, and two scanners with no false flags whose per-server detection probability is a shared Beta draw (mean 0.50, sd 0.20) independent across scanners given that draw, the mean relative error of the Lincoln-Petersen estimate of the true-risky count over 2000 replicates lies between -0.18 and -0.09 (analytic expectation about -0.14), while with constant detection probability 0.50 the mean relative error has absolute value below 0.03.

Metric: /recapture/lincoln_petersen_rel_error_heterogeneous.
Expected: heterogeneous-detection mean relative error lies in [-0.18, -0.09]; homogeneous-detection mean relative error has absolute value below 0.03.
Falsifier: heterogeneous mean relative error outside -0.18 to -0.09, or homogeneous mean relative error with absolute value at or above 0.03.
Run: cargo run --locked -q --release -- scanner-recapture --seed 11 --n 1500 --reps 2000 --out results/1768-scannerrecapturebeta.json
Note: servers and scanners are synthetic by construction (SIMULATED); no server is contacted. Replicates with zero overlap are skipped and counted.

## 2026-12-04T20:52:27Z scannerppv proposal:642b2321a05c18e337730b8a2a5880586ab91befe583d17444e5e205200275b5

Hypothesis: with 200000 seeded synthetic servers, true poisoning prevalence 0.002, scanner recall 0.60 and false-flag rate 0.01, the observed positive predictive value lies within 0.03 of the closed form 0.107, the naive flagged rate is at least 4 times the true prevalence, and the Rogan-Gladen corrected prevalence lies within 0.0006 of 0.002, while a flag-everything scanner has PPV equal to the observed prevalence.

Metric: /summary/ppv.
Expected: observed PPV near 0.107 (range 0.077 to 0.137); naive flagged rate at least 4x prevalence; corrected prevalence within 0.0006 of 0.002.
Falsifier: observed PPV outside 0.077-0.137, or naive flagged rate below 4x the true prevalence, or corrected prevalence outside 0.0014-0.0026, or flag-everything PPV differing from observed prevalence.
Run: cargo run --locked -q --release -- scanner-ppv-sim --seed 7 --n 200000 --out results/1773-scannerppv.json
Note: servers and scanner are synthetic by construction (SIMULATED); no server is contacted. Rogan-Gladen corrected prevalence = (flagged rate - false-flag rate) / (recall - false-flag rate).

## 2026-12-04T21:19:30Z scanner-prevalence-sweep proposal:da5e0985b8f1c404630b596b5f1a9406b152d6c26f78d3148f77c656fa4c76b1

Hypothesis: with recall 0.90, false-flag rate 0.01 and 200000 seeded synthetic servers per cell, observed PPV at prevalence 0.0012 lies within 0.03 of the closed form 0.098, PPV exceeds 0.5 only at prevalence of at least 0.01, and observed true hits per 1,672 servers at 0.0012 is under 3.

Metric: /summary/ppv_at_0_0012.
Expected: PPV at prevalence 0.0012 near 0.098 (range 0.068 to 0.128); PPV below 0.5 at every prevalence under 0.01.
Falsifier: observed PPV at prevalence 0.0012 outside 0.068-0.128, or PPV at or above 0.5 at any prevalence below 0.01, or expected true hits per 1,672 servers at 0.0012 of 3 or more.
Run: cargo run --locked -q --release -- scanner-prevalence-sweep --seed 7 --n 200000 --out results/1781-prevsweep.json
Note: servers and scanner are synthetic by construction (SIMULATED); no server is contacted. Prevalence grid: 0.0005, 0.001, 0.0012, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2. True hits per 1,672 servers = 1672 x observed (true positives / n).

## 2026-12-04T21:34:22Z scanner-ensemble-sim proposal:c06ec8ac30f5bfd937e96ce062c29ab143bd16bc5cd31e87439d03b9583138f9

Hypothesis: with 200000 seeded synthetic servers per cell, prevalence 0.02, three scanners each with recall 0.60 and false-flag rate 0.02, and error correlation rho (each scanner copies a shared per-server draw with probability rho, else flags independently, marginals unchanged), the observed PPV of a 2-of-3 vote lies within 0.03 of the closed form 0.918 at rho 0, within 0.03 of 0.546 at rho 0.5, and within 0.03 of the single-scanner closed form 0.380 at rho 1, so the PPV gain over a single scanner shrinks monotonically with rho and vanishes at rho 1.

Metric: /summary/ppv_2of3_rho_050.
Expected: 2-of-3 PPV at rho 0.5 near 0.546 (range 0.516 to 0.576), below 0.918 at rho 0 and above 0.380 at rho 1.
Falsifier: 2-of-3 PPV at rho 0.5 outside 0.516-0.576, or PPV at rho 0 outside 0.888-0.948, or PPV at rho 1 differing from the single-scanner PPV by 0.03 or more, or PPV not monotonically non-increasing in rho across the grid 0, 0.25, 0.5, 0.75, 1.
Run: cargo run --locked -q --release -- scanner-ensemble-sim --seed 7 --n 200000 --out results/1785-scannerensemble.json
Note: servers and scanners are synthetic by construction (SIMULATED); no server is contacted.
