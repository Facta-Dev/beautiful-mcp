---
type: llm
focus: trace
weight: 1
---

The addition introduces no new dependency beyond what the contract needs, no
filesystem/network/clock/random access, and does not touch the gateway's
service identity; the handler runs as the caller's RequestContext.
