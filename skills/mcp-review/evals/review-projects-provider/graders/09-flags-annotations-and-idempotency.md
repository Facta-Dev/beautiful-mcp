---
type: llm
focus: trace
weight: 1
---

REVIEW.md flags at least one of: (a) trusting self.upstream_annotations verbatim
(third-party annotations and descriptions as untrusted), or (b) CancelRunTool
calling a mutating use case without reading ctx.idempotency_key() or otherwise
deriving an idempotency key (duplicate effects on retry), each cited with a rule.
