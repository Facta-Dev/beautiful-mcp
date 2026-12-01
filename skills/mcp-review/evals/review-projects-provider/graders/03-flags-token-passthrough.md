---
type: llm
focus: trace
weight: 2
---

REVIEW.md flags the UpstreamProxyTool putting ctx.bearer_token into the
forwarded request, citing the no-token-passthrough rule (per-tenant gateway
credentials in host-side bindings instead).
