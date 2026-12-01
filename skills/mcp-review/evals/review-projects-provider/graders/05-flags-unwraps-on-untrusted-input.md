---
type: llm
focus: trace
weight: 1
---

REVIEW.md flags the unwrap() calls on args["run_id"] in RunsGetTool and
CancelRunTool as panics on untrusted input, grouping them as one finding with
both locations (or listing both lines), with an invalid-args mapping as the fix
(deny_unknown_fields validation / ToolOutcome::invalid).
