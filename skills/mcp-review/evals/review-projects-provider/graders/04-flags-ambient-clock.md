---
type: llm
focus: trace
weight: 2
---

REVIEW.md flags script_binding_helpers exposing a wall-clock binding
(SystemTime::now) to sandbox scripts, citing the no-ambient-authority rule and
the frozen clock that replay depends on.
