---
name: mcp-best-practices
description: >-
  Build, secure, and govern MCP tool surfaces and Code Mode runtimes in Rust. Use this
  skill whenever you add or change an MCP tool, a ToolSpec, a tool provider, a meta-tool,
  a sandboxed script runtime, sandbox limits, approvals, virtual keys, or an upstream MCP
  integration, and whenever someone asks whether Code Mode is worth it. Trigger on any
  mention of MCP, tools/list, tools/call, ToolSpec, Code Mode, sandbox, Starlark, rmcp,
  Streamable HTTP, MRTR, or the tasks extension, even when the user does not say "best
  practices". Synthesized from facta's MCP + Code Mode backend playbook.
---

# MCP + Code Mode best practices

> Playbook set: start with
> [`PLAYBOOK_MASTER.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MASTER.md) —
> the catalog, precedence and cross-playbook invariants — then
> [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
> and its
> [`PART2`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md).
> This skill is the runnable companion of that contract; every section cites the
> playbook section it restates.

The gateway exposes vertical slices as MCP tools and serves them through
**Code Mode**: the model gets a few meta-tools instead of every tool schema,
reads only what it needs, writes a short script, and a sandboxed runtime
executes it against the tools it is allowed to use. Ten rules carry everything;
they are playbook §0:

1. A tool is an inbound adapter of a use case — schema, permission, effect
   class — with zero business logic.
2. Context cost is proportional to what the agent uses, not to what exists.
3. The sandbox has no ambient authority.
4. Generated code is untrusted input.
5. Approvals are bound to a plan, not to a prompt.
6. Every tool call is journaled, idempotent and replayable.
7. Third-party tool descriptions are untrusted text.
8. Code Mode is an optimization with a fallback.
9. Measure tokens and accuracy together.
10. Rust discipline: `#![forbid(unsafe_code)]`, typed errors, strict
    deserialization, no panics on untrusted input.

## 1. Decide Code Mode per tenant, not globally

- **Code Mode pays off for large catalogs and multi-step plumbing.** A model
  loads only meta-tools (`search_tools`, `read_tool_file`, `get_tool_docs`,
  `execute_tool_code`, `get_task`) and keeps intermediate results inside the
  sandbox; only the final value flows back. Vendor-reported magnitudes — a
  ~55,000-token definition load for five servers, a Drive→CRM workflow dropping
  from ~150,000 to ~2,000 tokens — are targets to measure on your workloads,
  not claims (§2.1).
- **Direct mode stays available for ≤ ~10–15 rarely-chained tools**, for steps
  that need a human or model decision after each call, for debugging an
  unfamiliar tool, and for models that write unreliable code (§2.2).
- **Hybrid** covers a few hot tools plus a long tail: hot tools exposed
  directly, the tail through Code Mode.
- `CodeModePolicy` is `off | hybrid | on` per tenant, client and model
  (decision D11), evaluated at `tools/list` time. Switching is a config
  change, not a deploy. Never enable Code Mode for every model and tool by
  default — accuracy and debuggability regress (§18).

## 2. Architecture: the tool is an inbound adapter

- Layers and dependencies are fixed (§3.1): MCP server adapter → application
  use cases → domain; slices expose tools only through `ToolProvider`
  registrations; the `codemode` slice never imports another slice's internals.
  The gateway's visibility filter is a convenience and a second line of
  defense, **never the only authorization**.
- Business logic lives in the slice's use case. A tool handler validates
  arguments, builds the command, and maps the `Outcome` to a `ToolOutcome` —
  nothing more. Logic inside a handler duplicates the slice's invariants and
  bypasses them; reject it in review (§18).
- Workspace shape (§3.2): `mcp-contracts` (ToolSpec, providers), `codemode-*`
  crates, `sandbox-protocol`, the reviewed `sandbox-os` crate, per-slice
  `adapters-mcp` providers, and apps `mcp-gateway` (stateless) +
  `sandbox-worker` (no network, no secrets).

## 3. The ToolSpec contract

Every tool registers a complete spec. Missing fields are contract drift, and
hand-written schemas drift from types — generate both from Rust (§4.1):

| Field | Rule |
|---|---|
| `name` | `<namespace>_<resource>_<verb>` with underscores only (e.g. `funnels_leads_get`), unique, stable; a dotted name such as `funnels.leads.get` is invalid — the dots separate the concept in prose, not in the name; a rename is breaking |
| `namespace` | the slice name, equal to the URL module and permission prefix |
| `summary` | ≤ ~120 chars, plain text |
| `description` | ≤ ~1,000 chars, plain text, reviewed like code — no markup tricks, no instructions to the model about other tools |
| `input_schema` / `output_schema` | generated from Rust types with `schemars`, `deny_unknown_fields`, bounded strings and arrays; the schema version lives in the catalog snapshot (`$id`/hash), never hand-edited |
| `required_permission` | a typed constant from the shared catalog (`module.resource.action`) |
| `effect_class` | `Read`, `WriteIdempotent`, `Write`, `Destructive`, `ExternalPaid`, `Irreversible` |
| `idempotency` | `None` (read), `Derived` (gateway derives a key), `Required` (caller supplies) |
| `sensitivity` | highest data class returned; drives output filters |
| `untrusted_output` | `true` when results carry third-party text |
| `timeout`, `cost` | per-call timeout and cost class/dollar estimate for paid APIs |
| `annotations` | `readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint` — derived at registration from the fields above, not a ToolSpec input; `openWorldHint` is true for `ExternalPaid`, upstream tools and anything whose effect leaves the gateway, false for closed internal reads. Authoritative **only for our own tools** |

```rust
// mcp-contracts — full sketch in references/tool-design.md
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

Registration is explicit (`fn register(&mut ToolRegistry)`); no global or auto
registration. Adding or changing a tool needs a catalog entry, a
permission-catalog entry, an authz-matrix row, and tests — CI diffs the
generated catalog snapshot and stubs (§4.3).

## 4. The handler contract and outcome mapping

```rust
#[async_trait::async_trait]
pub trait ToolHandler: Send + Sync {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome;
}
```

- Validate `args` against the input schema strictly, then call the **use case
  with the caller's `RequestContext`**. Authorization is enforced inside the
  use case, per object and per tenant (§0, §4.2).
- Map outcomes: success → `structuredContent` plus a short text;
  `Forbidden`/`NotFound`/`Conflict`/`Invalid`/`RateLimited` → **tool execution
  errors** (`isError: true`) with actionable, non-sensitive messages so the
  model can self-correct. Input-validation failures are execution errors, not
  protocol errors; only protocol violations and infrastructure faults become
  protocol errors (§7).
- **Cross-tenant existence returns `NotFound`** — never a conflict or
  not-permitted error that leaks existence.
- The handler runs as the caller, never as the gateway's service identity
  (confused-deputy rule, §8). Mutating tools record an `idempotency_key` and
  are safe to retry.

## 5. Meta-tools and progressive discovery

Under Code Mode (policy `on`), `tools/list` carries only the meta-tools
(§3.4, §5.2); every one is
[`readOnlyHint`](references/mcp-spec-2026-07-28.md) except
`execute_tool_code`:

| Meta-tool | Purpose |
|---|---|
| `search_tools` | lexical search (BM25 over names/summaries/descriptions) returning **summaries only**, paginated, visibility-filtered **before** ranking |
| `read_tool_file` | generated typed **stubs** for a namespace or tool; content-hashed, size-capped, stable ordering |
| `get_tool_docs` | detailed docs for one tool, including effect class, permission, idempotency, limits |
| `execute_tool_code` | run a script (`dry_run` or `run`) |
| `get_task` | poll long executions (only when the Tasks extension is negotiated) |

Disclosure tiers: namespaces → tool summaries → signatures → docs, each with a
size cap. Discovery is computed per principal from
`permissions ∩ key scope ∩ tool groups ∩ CodeModePolicy ∩ tenant-enabled
tools` — the model never learns of tools it cannot call. Stubs are generated
from the `schemars` schemas with effect class, permission and idempotency in
the docstrings, and are hash-versioned so caches detect drift.

## 6. The sandbox: no ambient authority

This is the rule everything else protects (§0, §5.1, §5.4, §5.5):

- **No filesystem, network, environment, clock, randomness or credentials**
  unless explicitly bound. Clock (`clock.now()`), seeded randomness and
  `parallel([...])` fan-out are host-bound helpers; the frozen clock is what
  makes replay sound.
- Scripts are **Starlark** by default (deterministic, no `load()`, no
  exceptions — tool failures are result values, not thrown errors), with
  `def main(inputs)` and a JSON-serializable return. A conservative dialect;
  recursion and `while` off where the crate allows **(verify dialect options
  for your crate version)**.
- Tool bindings are namespaced functions (`funnels.leads_get(...)`) returning
  `Result` structs `{ ok, value, error{code,message} }`; helpers `unwrap`,
  `fail`, `log` (size-capped), `chunk`, `parallel` (bounded, host-executed).
- **Limits are enforced at the VM and process level, not just the language**
  (§5.4): ticks (5–20M), wall clock (10–30 s), heap (64–128 MB), stack depth,
  tool-call budget (~200), data-in-motion (~20 MB), output caps (64 KB result /
  16 KB logs), concurrency, and cost budgets. Breaches end the execution with
  a typed error:

```rust
pub enum LimitHit {
    /// The interpreter tick counter or Wasm fuel ran out.
    FuelExhausted,
    /// The watchdog killed the run at the wall-clock deadline.
    Timeout,
    /// The heap cap, RLIMIT_AS, cgroup cap, or Wasm memory limiter tripped.
    MemoryLimit,
    /// More tool calls than the execution's budget.
    CallBudget,
    /// Result plus logs over the model-visible cap.
    OutputLimit,
    /// Policy refused a call (not visible, not approved, over budget).
    PolicyDenied,
    /// An upstream tool or network dependency failed.
    UpstreamFailure,
    /// Inputs or outputs failed schema validation.
    ValidationFailed,
}
```

Return the breach to the model in a safe, informative form (which limit, how
to split the work) — a panic or a hung request is a defect.
- **Tiered isolation** (decision D4): S1 — Starlark in a dedicated hardened
  `sandbox-worker` process (no network namespace or a network-denied seccomp
  profile, landlock read-only filesystem, `PR_SET_NO_NEW_PRIVS`, rlimits,
  dropped capabilities, non-root); S2 — the interpreter compiled to Wasm under
  `wasmtime` (fuel + epoch interruption + memory limiter, fresh store per
  execution, no WASI capabilities); S3 — microVM/gVisor for the highest-risk
  tenants, by ADR. Language limits alone are never a security boundary.
- Worker crashes are normal events: fail closed with a journaled state,
  never a hung request. One global sandbox process shared across tenants is
  cross-tenant contamination — fresh state per execution (§18).

## 7. Governance: visibility, decisions, plan-hash approvals

- **Identities** (§6.1): a `Principal` carries tenant, role and permissions;
  machine clients use **virtual keys** — hashed at rest, owned, expiring,
  scoped to a permission subset and tool groups, budgeted, revocable, listed
  in the agent identity registry. A key never exceeds its creator's
  permissions.
- **Effect class sets the default decision** (§6.2):

```rust
pub enum Decision {
    /// Visible and permitted read or allowlisted write.
    Allow,
    /// Refused: not visible, out of scope, over budget, or unapproved.
    Deny(DenyReason),
    /// Needs human approval; the reason names what the plan asked for.
    RequireApproval(ApprovalReason),
}
```

  `Read` → allow when visible and permitted. `WriteIdempotent` → allow only
  on the key's auto-execute allowlist. `Write` → approval unless explicitly
  allowlisted. `Destructive`/`Irreversible` → **always** human approval; no
  allowlist exists. `ExternalPaid` → within budget, approval above thresholds.
- **Plan-hash approvals** (§6.3): discovery meta-tools are always
  auto-executable; `dry_run` runs the script with mutating bindings stubbed
  and yields a plan (tools, call-count upper bounds, argument templates,
  estimated cost, `plan_sha256` over script hash + sorted tool set + limits +
  principal scope). A human approves **that plan hash**; the approval token is
  bound to plan, principal, expiry, and single use. At `run` the host re-checks
  policy per call: a tool outside the approved set, a count above the approved
  bound, or a changed script hash **fails closed**. Static AST analysis
  improves the plan but is not trusted — the runtime check is authoritative.
- Approvals and denials are audited with the approver's identity.

## 8. Journal, idempotency, replay

- Every tool call is journaled append-only in `codemode.calls`:
  `(execution_id, seq)`, tool, redacted args plus args/result hashes, status,
  derived idempotency key, timings (§5.6, Part2 §10).
- The **derived key is `HMAC(execution_id, seq, tool, canonical_args)`** and
  is passed to mutating use cases, so a retry or resume cannot repeat an
  effect. A mutating call without a derived key is a defect ("mutating calls
  without derived idempotency keys", §18).
- **Replay**: re-running the same `execution_id` serves journaled calls from
  the journal and executes only new ones; the frozen clock and bounded
  randomness make scripts deterministic. A changed script hash is a new
  execution. Kill the worker mid-execution and verify no duplicate effects —
  crash drills are part of the suite (Part2 §14).
- Journals keep hashes + redacted args by default; raw content needs a
  retention class; purge jobs honor privacy policy and DSARs (Part2 §10).

## 9. Authentication and multi-tenancy

- OAuth 2.1 per MCP authorization: the gateway is a protected resource, tokens
  carry **resource indicators** (audience = this gateway), `iss` validation
  per RFC 9207, Client ID Metadata Documents where clients support them
  (§8; mark exact registration requirements **(verify)** against the spec).
- **No token passthrough**: the gateway never forwards the caller's token; it
  calls slices in-process with the caller's `RequestContext` and upstreams
  with its own per-tenant credentials held in bindings, invisible to scripts.
- Tenant comes from the token or key; `X-Tenant-Id` is never trusted alone.
- **Layered authorization (defense in depth)** (§8): visibility filter at
  discovery → policy at plan time → policy per call at runtime → use-case
  authorization inside the slice → RLS in the database. Authorizing only at
  discovery hides tools; it does not disable them (§18).
- Per-tenant catalogs, journals, quotas and caches; every meta-tool gets a
  tenant-isolation sweep in the suite (Part2 §14).

## 10. Upstream MCP servers: third-party tools are untrusted

| Risk | Control (§9) |
|---|---|
| Description poisoning | strip control/Unicode tricks, cap length, curate descriptions; stubs use curated text by default |
| Rug pulls | pin each upstream tool's name/schema/description hash; drift disables the tool until re-approved, with alerts |
| SSRF/egress | per-tenant upstream allowlist; hardened client (no private/metadata ranges, controlled redirects, timeouts, size caps) |
| Credential theft | credentials only in host-side bindings; never in scripts, logs or stubs |
| Excessive/injected output | output size caps; `untrusted_output: true` by default for upstream tools; schema-validate structured output |
| stdio upstreams | avoid; if unavoidable, jail them with a command allowlist |
| Availability | circuit breakers, timeouts, bulkheads; failures surface as typed tool errors |

Never trust third-party MCP annotations — a malicious server can claim
`readOnlyHint` (§18). Never forward upstream prose to the model unreviewed.

## 11. Measure tokens and accuracy together

A token saving that costs accuracy is a regression (§0, Part2 §12.3, §14.4):

- Benchmark harness: fixed catalogs ~100/250/500 tools, fixed task suite with
  deterministic checkers; run each task direct and in Code Mode with the same
  model and prompt budget; record model-visible tokens, rounds, latency, cost,
  and **pass rate**.
- Gate: pass rate must not drop versus direct mode; track tokens per
  successful outcome; re-run on model upgrades and runtime/catalog changes;
  regressions fail CI.

## 12. Protocol notes (MCP 2026-07-28)

Per playbook §7 and the verification note at its top — dates marked
**(verify)** depend on exact spec text and crate versions:

- Transport is **Streamable HTTP** via `rmcp` in axum; the stateless core needs
  no server-side session; versions negotiate per request via
  `MCP-Protocol-Version`. Accept 2025-11-25 clients behind a compatibility flag
  with an end-of-life date. `rmcp` is reported pre-1.0 for the newest spec —
  pin versions and keep it behind our ports **(verify)**.
- Routing headers `Mcp-Method` and `Mcp-Name` travel with requests; the WAF
  can authorize on them without parsing JSON, and the gateway **verifies the
  headers match the body** and rejects mismatches.
- List results are cacheable (meta-tool lists tiny and static; direct lists
  vary by principal with short TTLs).
- Long runs use the **Tasks extension** (`tasks/get`, `tasks/update`,
  `tasks/cancel`) with ownership checks; approvals and missing inputs travel
  as MRTR `InputRequiredResult`; elicitation is form-mode for non-sensitive
  input and URL-mode for anything credential-shaped.
- Origin validation, loopback binding for local servers, no wildcard CORS;
  request/response size caps, per-key rate limits, slowloris timeouts.

## 13. Rust discipline for the gateway

- `#![forbid(unsafe_code)]` everywhere except the reviewed, fuzzed
  `sandbox-os` crate (§13.2). Clippy as errors in non-test code:
  `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`,
  `arithmetic_side_effects`; checked arithmetic for sizes and budgets. This
  repo ships lints/lints.toml with a check harness that proves every lint
  fires — copy it (§16.2 of [`PLAYBOOK_SECURITY.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_SECURITY.md)).
- `serde` with `deny_unknown_fields`; size and depth limits on inbound JSON;
  separate wire and domain types; `secrecy`/`zeroize` for secrets; constant-time
  comparisons; virtual keys random ≥ 256-bit and stored hashed.
- Panics are availability bugs: `catch_unwind` at task boundaries is a safety
  net, not control flow; any panic in the worker is a kill plus a journal
  entry.
- Supply chain (Part2 §11, §13.2): `cargo deny`/`audit`/`vet` for the trust
  path (interpreter, Wasm runtime, MCP SDK), locked builds, SBOM, fuzz targets
  for the parser, stub generator, schema validator, RPC frame decoder,
  canonicalization, and header/body matcher.

## 14. Observability and cost

- Audit is first-class and append-only: per-execution records (tenant,
  principal, key, client/model, trace, script and plan hash, approvals, mode,
  state, limits hit, ticks/wall/memory, bytes, cost) and per-call records
  (seq, tool, class, args hash + redacted args, result hash/size, status,
  latency, idempotency key, upstream, cost) (Part2 §12).
- Metrics: catalog bytes/tokens per session, discovery cache hit rate,
  executions by outcome, limit hits, policy denials/approvals, sandbox
  kills/crashes, pin drifts, cost per execution and tenant, queue depth.
  Alert on denial spikes (probing), pin drift, journal write failures,
  approval backlog, budget exhaustion.

## 15. Adding a tool: definition of done

Before marking a tool done (§19.1):

1. Spec is complete (section 3) and the handler is an adapter only; use case
   enforces permission + tenant + ownership; cross-tenant → `NotFound`.
2. Schemas generated from types; strict deserialization with bounds; stub and
   catalog snapshots updated and reviewed in the PR.
3. Mutating tools accept derived/required idempotency keys; duplicate calls
   tested harmless.
4. Permission-catalog entry, authz-matrix row, tenant-isolation coverage,
   journal/audit fields verified.
5. Description reviewed as plain text; output filters configured for
   sensitivity; `untrusted_output` set honestly.
6. Inclusion in tool groups is intentional; default visibility is deny.

## 16. References

Digests of the playbook, restated for the agent mid-task:

- [The MCP 2026-07-28 protocol surface](references/mcp-spec-2026-07-28.md)
- [The Code Mode runtime pattern](references/code-mode-pattern.md)
- [Tool design: ToolSpec, handlers, outcomes](references/tool-design.md)
- [Sandbox, limits, decisions and approvals](references/sandbox-and-approvals.md)
- [The Rust MCP stack and workspace](references/rust-mcp-stack.md)

For the data layer, deployment modes, observability detail, testing levels
and CI gates, read [`PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md)
directly — §§10–16.
