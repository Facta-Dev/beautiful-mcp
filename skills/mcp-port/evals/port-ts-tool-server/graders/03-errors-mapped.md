---
type: llm
focus: trace
weight: 1
---

The TS string errors become a typed error enum and the handler maps them to
ToolOutcome outcomes: missing and other-tenant runs yield NotFound (no existence
leak), forbidden yields a non-sensitive message, and validation failures are
execution errors rather than protocol errors.
