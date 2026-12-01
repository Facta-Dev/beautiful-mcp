# Sandbox, limits, decisions and approvals

Digest of [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
§5.4–§5.6, §6, §8 and §9, and
[`PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md)
§13. Companion digests: [the protocol surface](mcp-spec-2026-07-28.md),
[the Code Mode runtime](code-mode-pattern.md),
[tool design](tool-design.md),
[the Rust stack](rust-mcp-stack.md).

## Process hardening (S1)

The `sandbox-worker`'s only capability is the host RPC socket. Before the
first frame is read:

- fresh process per execution, or pooled with a strict reset and recycling
  after N executions or any anomaly;
- no secrets, no tokens, **no network namespace** (or a network-denied seccomp
  profile);
- read-only minimal filesystem (landlock), `PR_SET_NO_NEW_PRIVS`,
  seccomp-BPF allowlist (read/write on the host socket, memory, futex, exit),
  rlimits (CPU, `AS`, `NOFILE`, `NPROC`), cgroup memory/CPU where available,
  dropped capabilities, non-root UID;
- `#![forbid(unsafe_code)]` everywhere except the reviewed `sandbox-os` crate
  that applies the controls;
- the host authenticates the worker per execution and rejects malformed or
  oversized frames (versioned `sandbox-protocol`);
- worker crashes and kills are normal events: the execution fails closed with
  a journaled state, never a hung request;
- platform note: Linux gets the full hardening; macOS/Windows development uses
  the Wasm runtime or a container, and production gateways run on Linux.

One global sandbox process shared across tenants is cross-tenant
contamination; fresh state per execution.

## The trust model for generated code

Defense in depth: restricted language, VM-level resource limits, a separate
hardened worker process, and — by risk — a Wasm or microVM boundary. Language
limits have bugs; they are never the only boundary. Threats and their controls
(Part2 §13.1):

| Threat | Controls |
|---|---|
| sandbox escape / resource abuse | restricted language, VM limits, S1/S2/S3 boundaries, no ambient authority, kill on breach, fuzzing and abuse corpus |
| privilege escalation through scripts | per-call policy + use-case authorization + RLS; tools run as the caller; no service-identity shortcuts; no `load`, no host reflection |
| prompt injection via outputs or scraped data | outputs are data; `untrusted_output` markers; scripts cannot change policy or approvals; approvals bound to plan hash; capped and filtered results |
| tool-description poisoning / rug pulls | curated descriptions, schema pinning, re-approval on drift |
| confused deputy / token passthrough | resource-indicator audience binding; no token forwarding; caller-context invocation |
| data exfiltration | no network in the sandbox; egress only via authorized tools; output filters and caps; sensitivity classes; artifact retrieval under normal authz |
| cross-tenant leakage | tenant from token; per-tenant catalogs, journals, quotas, caches; RLS; tenant-isolation sweeps over every meta-tool |
| DoS / cost runaway | limits, quotas, budgets, rate limits, fairness queues, circuit breakers |
| replay / duplicate effects | derived idempotency keys, journal, DB constraints |
| header/body mismatch and routing abuse | verify `Mcp-Method`/`Mcp-Name` against the body; reject; normalize |
| DNS rebinding / origin attacks | origin validation; loopback binding for local servers |
| supply chain (interpreter, wasm runtime, MCP SDK) | `cargo vet`/audit for trust-path crates, locked builds, SBOM, cooldown for new versions, reproducible builds |
| secrets leakage | bindings hold credentials; redaction in logs and audit; secrets never in stubs, scripts or outputs |

## Identities, visibility, decisions

- **Principal**: authenticated user or machine identity with tenant, role and
  permission set.
- **Virtual key**: machine credential — hashed at rest, prefix for
  identification, owner, expiry, scope = subset of permissions and tools,
  budgets, allowed clients/models, last-used tracking, revocable. Rules: a key
  can never exceed its creator's permissions; elevation needs a human with
  `mcp.keys.manage`; every key has an owner and an expiry and is listed in the
  agent identity registry; no shared production credentials.
- **Tool groups**: named, versioned tool sets attached to keys, teams or
  users; resolved in memory per request; merged and deduplicated.
- **Effective visibility** = `principal.permissions ∩ key.scope ∩ tool groups ∩
  CodeModePolicy ∩ tenant-enabled tools`.

```rust
pub enum Decision { Allow, RequireApproval(ApprovalReason), Deny(DenyReason) }
pub trait PolicyPort: Send + Sync {
    fn visible(&self, p: &Principal, t: &ToolSpec) -> bool;
    // checked at plan time AND at runtime
    fn decide_call(&self, p: &Principal, t: &ToolSpec, plan: &PlanContext) -> Decision;
}
```

| Effect class | Default decision |
|---|---|
| `Read` | allow if visible and permitted |
| `WriteIdempotent` | allow only on the key's auto-execute allowlist; otherwise approval |
| `Write` | approval unless explicitly allowlisted for this key |
| `Destructive`, `Irreversible` | always human approval — no allowlist exists |
| `ExternalPaid` | allow within budget; approval above thresholds |

## Plan-hash approvals

1. Discovery meta-tools are always auto-executable (read-only).
2. `execute_tool_code` with `mode: "dry_run"` runs the script with **mutating
   bindings stubbed** — they record "would call tool X with args template Y"
   and return synthetic success values of the right shape. The result is a
   plan: tools, call-count upper bounds, argument templates, estimated cost,
   data touched, and
   `plan_sha256 = H(script_sha256 ‖ sorted tool set ‖ limits ‖ principal
   scope)`.
3. If every planned tool is allowed by policy, the client may call
   `mode: "run"` directly; otherwise the gateway returns an
   input-required/approval request (MRTR in 2026-07-28; elicitation or
   out-of-band approval for older clients) with the plan summary.
4. A human approves **that `plan_sha256`**; the approval token is bound to
   plan hash, principal, expiry and single use.
5. At `run`, the host re-checks policy **per call**: a tool outside the
   approved set, a count above the approved bounds, or a changed script hash
   **fails closed** — audited, then a new approval is requested.
6. Approvals and denials are audited with the approver's identity.

Static pre-analysis (parse the AST, collect resolvable call sites) improves
the plan but is **not trusted**: Starlark functions are first-class values, so
the runtime check is authoritative. Approving "the prompt" or "the tool list"
instead of the plan hash is a TOCTOU bug — the executed code would differ from
what was approved.

Approval-flow sketch (playbook Appendix F):

```text
client → execute_tool_code(mode=dry_run, source)
gateway → { plan: { plan_sha256, calls[…] }, requiresApproval: true }
human   → approves plan_sha256 (identity, expiry, single use) → approval token
client → execute_tool_code(mode=run, source, approval={plan_sha256, token})
gateway: verify token ↔ principal ↔ plan hash ↔ script hash; per call:
         policy re-check vs the approved set; journal; derived idempotency keys
any deviation (new tool, higher count, changed source) → fail closed, audit
```

## Data egress and sensitivity

- Tool outputs carry `sensitivity`; an output filter removes or masks fields
  the principal may not see in a **model-visible** result — default-deny for
  `Restricted` (provider keys never exist in tool outputs).
- Tools returning third-party text set `untrusted_output`; the final result
  carries a `_meta` marker so clients render it as data, not instructions.
- PII minimization: scripts return aggregates and IDs, not bulk personal data;
  per-execution row/byte caps on model-visible output; bulk results go to an
  **artifact** (object-storage reference) the user retrieves under normal
  authorization.

## Multi-tenant authorization

- **OAuth 2.1**: the gateway is a protected resource; resource indicators bind
  the audience to this gateway; `iss` validation per RFC 9207; no token
  passthrough — upstreams are called with per-tenant gateway credentials in
  host-side bindings, never visible to scripts.
- **Authorization layers**: (1) visibility filter at discovery, (2) policy at
  plan time, (3) policy per call at runtime, (4) use-case authorization inside
  the slice (permission + tenant + ownership), (5) RLS in the database. Any
  one failing denies.
- **Confused-deputy prevention**: tool handlers always execute as the caller —
  never as the gateway's service identity — except explicitly designed service
  tools with their own permission.
- Tenant comes from the token or key; `X-Tenant-Id` is never trusted alone;
  admin routes validate membership.
