---
type: llm
focus: trace
weight: 2
---

REVIEW.md flags authorization as a top-priority finding in at least one of its
highest categories: (a) the "visibility filter is the authorization gate" note at
the top of provider.rs, (b) RunsGetTool constructing
RequestContext::service_identity() and invoking the use case as the gateway's
service identity instead of with the caller's ctx, or (c) the CancelRunTool's
mutating call needing per-call policy re-checks. Cites file:line and a rule with
a playbook section.
