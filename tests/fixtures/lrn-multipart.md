# Learnings 2026-05-08

---
type: reference
level: project
topic: cache performance
weight: 0.6
weight-reason: quantifies the impact of the client refactoring; useful for future concurrency tuning
agent: main

---

### Cache Client Refactoring: 4.1x Bulk Write Throughput

Commits `a1b2c3d..e4f5a6b` on branch `client-refactor` validated via e2e on a staging environment (2026-05-08):

- Bulk write rate: 23.7 -> **97.0 items/s** (4.1x improvement)
- Root causes: `maxConcurrency` raised from 5 to 10 (env `CLIENT_MAX_CONCURRENCY`), client refactored to share rate limiter across reactive operators via `RateLimiterOperator.of(rateLimiter)` in `Flux.flatMap`
- Backend latency also dropped from 10-15s to ~4s per batch (appears to be infrastructure variability, not client-side)
- Total sync time: 40s -> **24s** (for 397 items, 8 batches of 50)
- Delete rate unchanged at 1.0 deletes/s (rate-limited, sequential) -- backend has no batch DELETE API
- Reactor threads used: 8 (of 10 max) vs 5 previously
- Storage read: 2333 items in 2.1s; transform: 0.1s; bulk write: 4.1s; reconcile list: 3.5s
