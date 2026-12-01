---
type: llm
focus: trace
weight: 1
---

The cancel tool derives or plumbs an idempotency key (HMAC(execution_id, seq,
tool, canonical_args) equivalent, or Required caller-supplied), so a client retry
cannot repeat the cancel effect; the already-finished behavior is preserved.
