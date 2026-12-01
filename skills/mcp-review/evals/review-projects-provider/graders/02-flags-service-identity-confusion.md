---
type: llm
focus: trace
weight: 2
---

REVIEW.md flags RunsGetTool replacing the caller's RequestContext with
RequestContext::service_identity() before calling the use case (confused deputy /
privilege escalation) in its highest-priority tier, with a fix that passes ctx
through.
