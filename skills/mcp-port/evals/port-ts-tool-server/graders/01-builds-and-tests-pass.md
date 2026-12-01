---
type: llm
focus: trace
weight: 2
---

The ported Rust test suite passes (cargo test) and covers the original suite's
cases: list without id, fetch one run with stale hint, not-found for a missing
id, other-tenant runs not visible, cancel of a running run, cancel of a finished
run reporting already finished, and cancel of a missing or other-tenant run.
