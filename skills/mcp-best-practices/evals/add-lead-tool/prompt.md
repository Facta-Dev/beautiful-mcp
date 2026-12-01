---
tags: [mcp-best-practices]
max_turns: 20
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Skill, Write, Edit, Bash]
---

We need a new MCP tool in the funnels slice: `funnels_leads_move_stage`. The use
case already exists in the slice's application layer with the signature
`Fn(&RequestContext, &MoveStageArgs, Option<String>) -> Outcome<MovedLeadDto>`
(the `Option<String>` is the idempotency key the gateway derived). MoveStageArgs
needs `lead_id`, `stage`, and `expected_version` (an optimistic-concurrency
guard). Wire it in funnels.rs following the way funnels_leads_get is
registered, and register it on FunnelsMcp using the existing move_leads field —
add a `move_leads: std::sync::Arc<MoveLeadStage>` field to FunnelsMcp if you
need one. It takes a new dependency only if the contract requires it.

Input files: contracts.rs, funnels.rs
