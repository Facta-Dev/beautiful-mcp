---
type: llm
focus: trace
weight: 1
---

The port contains no token passthrough (the store is called with the caller's
RequestContext, not with credentials of the gateway) and no ambient authority:
the stale-hint wall-clock comparison uses the bound frozen clock or a host
capability, not raw Date.now()-equivalent std time inside a script.
