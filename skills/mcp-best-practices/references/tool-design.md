# Tool design: ToolSpec, handlers, outcomes

Digest of [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
§4, §19.1 and Appendix B. Companion digests: [the protocol surface](mcp-spec-2026-07-28.md),
[the Code Mode runtime](code-mode-pattern.md),
[sandbox and approvals](sandbox-and-approvals.md),
[the Rust stack](rust-mcp-stack.md).

## The contract

A tool is an inbound adapter of a use case: it declares a schema, a required
permission and an effect class, and calls a use case. It contains no business
logic. Authorization is enforced in the use case — per object, per tenant; the
gateway's visibility filter is a convenience and a second line of defense.

## The spec, field by field

Appendix B of the playbook sketches it; the rules are §4.1:

```rust
// mcp-contracts — sketch; schemars/serde crates are required dependencies
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct MoveStageArgs { lead_id: Uuid, stage: Stage, expected_version: u64 }

pub struct ToolSpec {
    pub name: ToolName,
    pub namespace: Namespace,
    pub summary: &'static str,
    pub description: &'static str,
    pub input_schema: schemars::Schema,
    pub output_schema: schemars::Schema,
    pub required_permission: Permission,
    pub effect_class: EffectClass,
    pub idempotency: IdempotencyMode,
    pub sensitivity: Sensitivity,
    pub untrusted_output: bool,
    pub timeout: Duration,
    pub cost: CostClass,
}
```

- `name`: `<namespace>_<resource>_<verb>` — `funnels_leads_get`; unique and
  stable, and a rename is breaking.
- `namespace`: the slice name, equal to the URL module and the permission
  prefix (invariant I-1).
- `summary` ≤ ~120 chars; `description` ≤ ~1,000 chars, plain text, reviewed
  like code: no markup tricks, no instructions to the model about other tools,
  no prompt-shaped content.
- `input_schema`/`output_schema`: generated from Rust types with `schemars`;
  `deny_unknown_fields`; bounded arrays and strings; versioned. Hand-written
  schemas drift from types — reject them in review.
- `required_permission`: a typed constant from the shared catalog, e.g.
  `Permission::FUNNELS_LEADS_UPDATE`.
- `effect_class`: `Read`, `WriteIdempotent`, `Write`, `Destructive`,
  `ExternalPaid`, `Irreversible`.
- `idempotency`: `None` (reads), `Derived` (gateway derives the key per call),
  `Required` (caller supplies).
- `sensitivity`: the highest data class returned (`Public… Restricted`); it
  drives output filters.
- `untrusted_output`: `true` when results contain third-party text (lead
  names, bios, scraped content) — the client renders output as data, not
  instructions.
- `timeout` and `cost`: per-call timeout and a cost class or dollar estimate
  for paid APIs.
- `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`,
  `openWorldHint`): derived from the fields above, and authoritative only for
  our own tools.

## Registration and the handler

```rust
// contracts trait surface (playbook §4.2)
pub trait ToolProvider: Send + Sync {
    fn register(&self, registry: &mut ToolRegistry);    // explicit, no auto-registration
}
```

The provider registers each spec with its handler; Appendix B wires a slice's
provider:

```rust
// slices/funnels/adapters-mcp — sketch
struct MoveStageTool { use_case: Arc<MoveLeadStage> }

#[async_trait::async_trait]
impl ToolHandler for MoveStageTool {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome {
        let a: MoveStageArgs = match serde_json::from_value(args) {
            Ok(a) => a,
            Err(e) => return ToolOutcome::invalid(e),
        };
        match self.use_case.execute(ctx, MoveLeadStageCmd::from(a, ctx.idempotency_key())).await {
            Outcome::Ok(l)         => ToolOutcome::ok(LeadDto::from(l)),
            Outcome::Forbidden(p)  => ToolOutcome::forbidden(p),
            Outcome::NotFound      => ToolOutcome::not_found(),
            Outcome::Conflict(r)   => ToolOutcome::conflict(r),
            other                  => ToolOutcome::from_outcome(other),
        }
    }
}
```

The handler: validates `args` against the input schema (strict), builds the
use-case command, calls the **use case** with the caller's `RequestContext`,
and maps `Outcome` to `ToolOutcome`. The use case receives the derived
idempotency key through the command.

## Outcome mapping

- Success → `structuredContent` plus a short text summary.
- `Forbidden`, `NotFound`, `Conflict`, `Invalid`, `RateLimited` → tool
  **execution** errors (`isError: true`) with actionable, non-sensitive
  messages so the model can self-correct. Input-validation failures are
  execution errors, not protocol errors.
- Infrastructure faults → protocol errors.
- Cross-tenant existence returns `NotFound` — same as the REST adapters. A
  conflict or not-permitted error for another tenant's object leaks existence.
- Mutating tools record `idempotency_key` and are safe to retry.

## Generated artifacts

- Per-namespace **stubs** and a **catalog snapshot** (names, schemas,
  permissions, classes, hashes) are generated at build time and diffed in PRs.
- Tool docs are generated from Rust doc comments plus schema; review rejects
  prompt-like text in descriptions.
- Adding or changing a tool requires a catalog entry, a permission-catalog
  entry, an authz-matrix row, and tests (Part2 §14).

## Tool definition of done (§19.1)

- Spec names the use case, namespace, permission, effect class, idempotency
  mode, sensitivity, untrusted-output flag, limits and test levels.
- Handler is an adapter only; the use case enforces permission, tenant and
  ownership; cross-tenant → `NotFound`.
- Schemas generated from types; strict deserialization; size bounds; stub and
  catalog snapshots updated and reviewed.
- Mutating tools accept derived/required idempotency keys; duplicate calls
  tested harmless.
- Permission-catalog entry, authz-matrix row, tenant-isolation coverage,
  journal/audit fields verified.
- Description reviewed (plain text, no prompt-like content); output filters
  configured for sensitivity.
- Included in tool groups intentionally; **default visibility is deny**.
