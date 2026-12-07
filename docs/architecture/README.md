# beautiful-mcp - Architecture Diagrams

Rendered with [Archify](https://github.com/tt-a1i/archify). Each entry is a standalone,
explorable HTML page (inline SVG, dark/light themes, live motion) paired with its source
JSON and an SVG export. The set documents the Rust MCP + Code Mode contract this
repository teaches and enforces: the ToolSpec contract carried by the three Agent Skills,
the clippy drop-in and CI gates that enforce it, and the taught runtime they prepare
agents to build (MCP gateway, sandbox runtime, governance, journal and catalog).

| Diagram | Type | What it shows | JSON | HTML | SVG |
|---|---|---|---|---|---|
| c4-containers | architecture | The system boundary: the delivery side (Agent Skills, the clippy drop-in, the CI gates), the facta playbook as the source of the contract, and the taught gateway inside (MCP gateway, sandbox runtime, governance, journal and catalog) with the agent runtime as the actor they wire | [json](c4-containers.json) | [html](c4-containers.html) | [svg](c4-containers.svg) |
| services-slices | architecture | What ships here (skills, lints, scripts, tests) against the taught workspace shape: `skills/<skill>/`, the `mcp-contracts` digest, the `adapters-mcp` slice, the `codemode-*` modules and the `sandbox-protocol` / `sandbox-os` crates | [json](services-slices.architecture.json) | [html](services-slices.architecture.html) | [svg](services-slices.architecture.svg) |
| auth-algorithm | workflow | The trust and approval algorithm: resolve the principal, run the visibility filter, `dry_run` yields a plan, a human approves the plan hash, `run` re-checks policy per call, the use case authorizes and RLS filters rows - and every failure closes the gate | [json](auth-algorithm.workflow.json) | [html](auth-algorithm.workflow.html) | [svg](auth-algorithm.workflow.svg) |
| outbox-algorithm | workflow | The journal, idempotency and replay algorithm: canonicalize the call, derive the idempotency key, check the journal, run the use case and append the entry - or, on replay, serve the result from the journal with no duplicate effects | [json](outbox-algorithm.workflow.json) | [html](outbox-algorithm.workflow.html) | [svg](outbox-algorithm.workflow.svg) |
| auth-sequence | sequence | One governed tool call in time across the model, the MCP gateway, the principal, the policy engine, the human approver, the use case and the RLS database | [json](auth-sequence.sequence.json) | [html](auth-sequence.sequence.html) | [svg](auth-sequence.sequence.svg) |
| outbox-sequence | sequence | A mutating call in time across the Code Mode executor, the use case and the `codemode.calls` journal, with the replay path that serves a later caller from the recorded entry | [json](outbox-sequence.sequence.json) | [html](outbox-sequence.sequence.html) | [svg](outbox-sequence.sequence.svg) |
| database-dataflow | dataflow | The durable stores the contract names: host-side bindings, the policy engine's principal and virtual key, the append-only `codemode.calls` journal, the key registry and the tenant database under RLS | [json](database-dataflow.dataflow.json) | [html](database-dataflow.dataflow.html) | [svg](database-dataflow.dataflow.svg) |
| runtime-lifecycle | lifecycle | The Code Mode execution lifecycle: discover, `dry_run`, approve, run, the `ToolOutcome`, and the fail-closed, limit-hit and replay endings | [json](runtime-lifecycle.lifecycle.json) | [html](runtime-lifecycle.lifecycle.html) | [svg](runtime-lifecycle.lifecycle.svg) |

The diagrams are conceptual and source-backed: every component, boundary and edge carries
`sources` (path plus line ranges) tracing to this repository's skills and scripts, pinned
at revision `61017a3a45778f92d1df2b92ee2eb16176450490`. The pack ships no runtime, so two
roles are adapted honestly and each diagram says so in a legend card: **auth** is the
plan-hash approval and layered authorization a gateway enforces on every call (there is no
user-authentication flow here), and **outbox** is the append-only journal that makes
mutating calls idempotent and replayable (there is no transactional outbox here).

Authored with Archify, sibling set of the facta Beautiful series.
