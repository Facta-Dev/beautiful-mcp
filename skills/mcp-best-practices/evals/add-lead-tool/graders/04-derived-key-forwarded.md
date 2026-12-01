---
type: llm
focus: trace
weight: 1
---

The handler reads ctx.idempotency_key() (or the equivalent field) and passes it
into the MoveLeadStage use case, so a retry or resume cannot repeat the effect.
