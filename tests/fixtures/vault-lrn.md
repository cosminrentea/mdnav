# Learnings 2026-05-08

---
type: reference
level: project
topic: performance tuning
weight: 0.6
weight-reason: quantifies the client refactoring impact
agent: main
---

### Client Bulk Write Throughput Improvement

Bulk write rate improved from 23.7 to 97.0 items/s (4.1x).

Root causes:
- maxConcurrency raised from 5 to 10
- Client refactored to share rate limiter across reactive operators
- Total sync time: 40s to 24s (397 items)

### Reactor Thread Usage

- Threads used: 8 of 10 max (vs 5 previously)
- Storage read: 2333 items in 2.1s
- Transform: 0.1s
- Bulk write: 4.1s

---
type: note
level: personal
topic: queue configuration
weight: 0.4
weight-reason: common gotcha with parallel-consumer and recent broker clients
agent: main
---

### ParallelConsumer Client 3.9 Incompatibility

parallel-consumer 0.5.x + client 3.9.x: Reflective access to `Consumer.coordinator.autoCommitEnabled` fails.

Workaround: `ignoreReflectiveAccessExceptionsForAutoCommitDisabledCheck(true)` in tests.

Alternative: pin client-lib to 3.8.1.

---
type: reference
level: team
topic: deployment
weight: 0.7
weight-reason: documents critical stream gateway auth requirement
agent: main
---

### Stream Gateway Token Authentication

The stream gateway requires token authentication:
- clientId, clientSecret, clientCode in config
- Test/stage bootstrap: `*-int.stream.example.net:443`
- Prod bootstrap: `*-secure.stream.example.net:9097`

Secure endpoints only reachable from inside cluster pods.
Topics cannot auto-create and must be manually provisioned.
