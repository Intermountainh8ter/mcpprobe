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
