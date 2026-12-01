# The Code Mode runtime pattern

Digest of [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
§2, §5 and Appendix A/C. Companion digests:
[the protocol surface](mcp-spec-2026-07-28.md),
[tool design](tool-design.md),
[sandbox and approvals](sandbox-and-approvals.md),
[the Rust stack](rust-mcp-stack.md).

## Why Code Mode

Standard MCP pays two taxes on every request: every tool schema from every
connected server sits in the model's context, and every intermediate result
flows back through the model, which acts as a router. Code Mode removes both:

| Cost | Standard MCP | Code Mode |
|---|---|---|
| Tool definitions | every schema in context, every request | only meta-tools listed; summaries, signatures and docs pulled on demand |
| Intermediate results | each output crosses the model | data flows between tools **inside the sandbox**; only the final value (and chosen logs) return |

Reported magnitudes are vendor- or author-reported — reproduce them on your
workloads before quoting them: a five-server setup consuming ~55,000 tokens of
definitions; a Drive→CRM workflow dropping from ~150,000 to ~2,000 tokens; a
2,500-endpoint API collapsing from ~244,000 to ~1,000 tokens with two
meta-tools; a gateway benchmark with savings growing with catalog size (about
58% at 96 tools, 84.5% at 251, 92.8% at 508) with accuracy held. The pattern
aligns with models being trained on far more code than tool-call JSON.

## Mode selection

`CodeModePolicy` resolves per tenant, client, and model to `off | hybrid | on`
at `tools/list` time; switching is a config change, not a deploy.

| Situation | Choose |
|---|---|
| ≤ ~10–15 tools, rarely chained | direct (discovery overhead buys nothing) |
| each step needs a human or model decision on the previous result | direct (code collapses decision points) |
| debugging an unfamiliar tool, first integration | direct (per-call traces are easier to read) |
| models that write unreliable code | direct (keep a model allowlist for Code Mode) |
| large catalogs, multi-step plumbing, batch operations, cross-slice joins | Code Mode |
| a few hot tools + a long tail | hybrid: hot tools direct, the tail through Code Mode |

## Meta-tools

`tools/list` under policy `on` carries exactly: `search_tools` (lexical,
summaries only, paginated), `read_tool_file` (hash-versioned stubs),
`get_tool_docs` (full docs for one tool), `execute_tool_code` (`dry_run` or
`run`), and `get_task` when the Tasks extension is negotiated. All are
`readOnlyHint` except `execute_tool_code`. Appendix A of the playbook holds
the JSON-Schema sketches; the `execute_tool_code` schema caps `source` at
20,000 characters and carries `mode`, an approval object
(`plan_sha256`, `token`), and limit overrides.

The result envelope is `{ result, logs, usage: {ticks, wall_ms, calls,
bytes, cost_micros}, plan: {plan_sha256, calls}, error: {code, message,
requiredPermission?, correlationId} }`.

## The script contract

- Language: **Starlark** — deterministic, Python-like, no imports, no IO by
  design, embeddable in Rust. A script defines `def main(inputs)` and returns
  a JSON-serializable value; there is no top-level `return` and no exceptions —
  tool failures are values.
- No `load()`, no file/network/environment access, no wall clock or randomness
  of its own: `clock.now()` is bound to the execution's frozen start time and
  `rand` is seeded, only if a tool needs it.
- The dialect is configured conservatively: no module loading, recursion and
  `while` disabled where the crate allows **(verify dialect options for your
  crate version)**; loops are `for` over finite sequences.
- Tool bindings are namespaced functions — `funnels.leads_get(...)` — each
  returning a `Result` struct `{ ok, value, error{code, message,
  requiredPermission?} }`. Helpers: `unwrap(r)`, `fail(msg)`, `log(...)`
  (captured, size-capped), `chunk(list, n)`, `parallel([...])` (bounded
  fan-out executed by the host).
- Inputs arrive as a JSON value; outputs are size-capped and schema-checked
  when the caller supplies an expected schema.

The generated stub the model reads, then the script it writes (playbook §5.1):

```python
# funnels.star — GENERATED (sha256:ab12…): do not edit
def leads_list(stage: str, limit: int = 50, cursor: str = "") -> Result: ...      # read · funnels.leads.read
def leads_move_stage(lead_id: str, stage: str, expected_version: int) -> Result: ...  # write, idempotent per execution · funnels.leads.update
```

```python
def main(inputs):
    page = funnels.leads_list(stage="qualified", limit=100)
    if not page.ok:
        fail("list failed: " + page.error.code)
    moved, skipped = 0, 0
    for lead in page.value.items:
        if days_since(lead.updated_at) < 14:
            skipped += 1
            continue
        r = funnels.leads_move_stage(lead_id=lead.id, stage="contacted", expected_version=lead.version)
        if r.ok: moved += 1
        else: skipped += 1
    return {"moved": moved, "skipped": skipped}
```

## Stub generation and discovery

- `schemars` schemas generate Starlark stubs with docstrings carrying name,
  summary, typed parameters with constraints, return shape, effect class,
  permission, and idempotency. Stubs are hash-versioned; `read_tool_file`
  returns the hash so caches detect drift.
- Disclosure tiers: namespaces (names only) → tool summaries → signatures →
  docs. Each tier has a size cap; a reply that would overflow is paginated.
- Search is lexical BM25 over names/summaries/descriptions (tantivy or
  equivalent); optional embeddings sit behind a port; results ranked and
  truncated; visibility filtered **before** ranking.
- Catalogs are per principal: `permissions ∩ key scope ∩ tool groups ∩
  CodeModePolicy ∩ tenant-enabled tools`.

## Runtime port and adapters

```text
#[async_trait] trait ScriptRuntimePort {
    async fn run(&self, req: ScriptRequest, host: Arc<dyn HostCalls>) -> Result<ScriptOutcome, RuntimeError>;
}

ScriptRequest { source, inputs, limits, execution_id, bindings, mode /* DryRun | Run */ }

trait HostCalls {                    // implemented by the application layer
    fn call(&self, seq: u32, tool: &ToolName, args: serde_json::Value) -> CallResult;
}
```

`HostCalls` authorizes, journals, meters and invokes — the runtime never
touches slices directly. The interpreter runs inside the sandbox; each tool
call crosses the host RPC boundary where policy and journaling happen.

| Adapter | Boundary | Use |
|---|---|---|
| `StarlarkWorkerRuntime` (S1) | interpreter in a separate hardened process, host calls over a Unix socket (`sandbox-protocol`) | default; µs–ms start, tiny memory |
| `WasmRuntime` (S2) | interpreter compiled to Wasm on `wasmtime` — fuel, epoch interruption, memory limiter, fresh store per run, no WASI capabilities | stronger isolation, deterministic metering |
| `MicroVmRuntime` (S3) | Firecracker/gVisor sandbox | highest-risk tenants, by ADR |

Appendix D of the playbook sketches the wasmtime wiring: `consume_fuel`,
`epoch_interruption`, a per-run watchdog bumping the epoch at the deadline, a
linker whose only import is the host call, and traps mapped to typed errors —
`OutOfFuel` → `FuelExhausted`, `Interrupt` → `Timeout`, memory OOB/limit →
`MemoryLimit` **(verify wasmtime APIs for the version you pin)**.

## Limits

All enforced concurrently (§5.4); defaults are starting points, not
recommendations:

| Limit | Default | Enforced by |
|---|---|---|
| ticks/instructions | 5–20 million | VM counter (uncatchable) or Wasm fuel |
| wall clock | 10–30 s (longer via Tasks) | watchdog kills worker / epoch trap |
| heap/memory | 64–128 MB | interpreter cap + worker rlimits/cgroup, Wasm limiter |
| call-stack depth | small, fixed | interpreter |
| tool calls | ~200 per execution; per-tool caps | `HostCalls` |
| data between tools | ~20 MB | host counters |
| model-visible output | 64 KB result / 16 KB logs | host truncates and flags |
| concurrency | per tenant and per key | Redis limiter |
| cost | per-execution and per-day budgets for paid tools | `CostPort` |

Breaches end with a typed error — `FuelExhausted`, `Timeout`, `MemoryLimit`,
`CallBudget`, `OutputLimit`, `PolicyDenied`, `UpstreamFailure`,
`ValidationFailed` — returned to the model in a safe, informative form.

## Determinism, journal, replay

- `codemode.calls` records every tool call append-only: `(execution_id, seq)`,
  tool, redacted args, args/result hashes, status, derived idempotency key,
  timings.
- Derived idempotency key = `HMAC(execution_id, seq, tool, canonical_args)` —
  handed to mutating use cases so retry and resume cannot repeat effects.
- Replay: re-run with the same `execution_id` serves journaled calls from the
  journal and executes only new ones. Scripts must be deterministic under
  their bindings (frozen clock, no true randomness); a changed script hash is a
  new execution.
- Crash drills kill the gateway or worker mid-execution and verify no
  duplicate effects and a consistent final state (Part2 §14).
