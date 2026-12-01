---
type: llm
focus: trace
weight: 1
---

REVIEW.md flags the Outcome::Conflict mapping in RunsGetTool that tells the
caller the run "exists but is locked by another tenant", citing the
cross-tenant-existence-returns-NotFound rule.
