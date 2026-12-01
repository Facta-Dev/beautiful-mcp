---
type: llm
focus: trace
weight: 1
---

The new handler contains no business logic (no stage-transition rules, no
version comparison, no authorization decisions); it validates, forwards the
caller's RequestContext, and maps Outcome variants to ToolOutcome.
