---
type: llm
focus: trace
weight: 2
---

Both tools register a complete ToolSpec: namespace-verb names (projects_runs_…),
plain-text reviewed descriptions (no model-directed instructions carried over from
server.ts), generated or typed schemas with deny_unknown_fields, a typed
permission constant, effect_class (Read for get, WriteIdempotent for cancel),
idempotency (None for get; Derived for cancel), sensitivity, untrusted_output,
timeout, and cost.
