# NEDB performance evidence board

Baseline 5e05c0d. Rust library suite PASS (682 passed, three ignored). The six local comparison records cover 500 and 2,500 orders, three trials, durable and relaxed profiles. Candidate raw and normalized metrics are pending integration. Forensic data and known failures count separately from successful measurements.

| Owner | Worktree branch | Current work and dependency | Correctness / integrity | Next gate |
|---|---|---|---|---|
| Chronos | overdrive/chronos | Temporal postings and version reachability, prototype 2e4a414 | FAIL on baseline repeated recreation | Sentinel differential retest |
| Vector | overdrive/vector | Joined-row allocation, group selection | Pending | SQL semantics and benchmark |
| Atlas | overdrive/atlas | Warm checkpoint verification and rewrite cost | Pending | Reopen and invalid checkpoint |
| Sentinel | overdrive/sentinel | Independent mutation and integrity oracle | Baseline historical mismatch reproduced | Exact candidate rerun |
| Abacus | overdrive/abacus | Benchmark validity and retained trial results | Baseline query oracle PASS for measured workloads | Exclusive runner window |
| Circuit | overdrive/circuit | Reader/writer overlap | Pending specialist slot | Mixed workload |
| Ledger | overdrive/ledger | Existing store upgrade, downgrade and crash tests | Pending | Candidate release binary |
| Forge / Oracle | perf/temporal-sql-execution | Python history, integration, CI and release evidence | Promotion blocked | Integrate and run full suite |
