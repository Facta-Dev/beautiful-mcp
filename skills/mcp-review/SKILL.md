---
name: mcp-review
description: >-
  Review MCP servers, tool surfaces, sandbox runtimes, and governance config against the
  facta MCP + Code Mode contract, and write a prioritized report where every finding cites
  the rule it breaks and shows the fix. Use whenever the user asks to review, audit, or
  check an MCP gateway, ToolSpec, tool provider, meta-tool, sandbox worker, approval
  flow, virtual-key config, or upstream integration, or asks whether their MCP server is
  safe or governed, even if they don't say "review". Pairs with the mcp-best-practices
  skill, which covers writing new tools.
---

# MCP review

Review an MCP server or tool surface against the same contract the
`mcp-best-practices` skill teaches, and report what to change. The output is a
review, not a rewrite: the reader decides what to fix. Only rewrite code when
the user asks for that.

> Playbook set: start with
> [`PLAYBOOK_MASTER.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MASTER.md) —
> then
> [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
> and its
> [`PART2`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md).
> This skill restates that contract as a review checklist; `§N` cites the
> playbook section.

## Deterministic pre-pass (Open Code Review)

Before walking the checklist, let `ocr` decide *what* to review and seed the
rule set:

1. `ocr delegate preview --format json` lists the reviewable files, the
   excluded files and the reason; review every reviewable file.
2. `ocr delegate rule --format json <path...>` returns the base rule group per
   language; treat it as the minimum bar under this skill's categories.
3. For a deeper pass, `ocr review --audience agent --format json --model <tier>`
   runs OCR's native pipeline over the same diff; fold its critical/high
   findings into the verdict.

Delegation is LLM-free. Native review reuses the Claude Code endpoint when
`ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN` are set, and takes the model
from `--model`. If `ocr` is not on `PATH`, note it and continue with the
checklist. A critical/high finding from either mode is a BLOCK.

## 1. Decide the scope

- **What to read.** Review exactly what the user pointed at: a tool provider
  file, a slice's `adapters-mcp`, the runtime adapter, the policy engine, the
  governance TOML, a diff — or the whole gateway. For a diff, review the
  changed lines and anything they break.
- **Which part of the stack.** Tool adapter (§4), sandbox runtime (§5),
  governance/policy (§6), protocol layer (§7), upstream integration (§9), or
  data layer (Part2 §10). The threats differ: an adapter review hunts
  authorization and contract drift; a runtime review hunts sandbox breaks; a
  governance review hunts TOCTOU and scope creep.
- **Third-party surface.** An upstream MCP integration is reviewed against
  §9: pinning, description curation, egress rules, credential bindings.

## 2. Priority order — what fails first

Rank findings by what can be lost. From top of the stack down:

1. **Ambient authority in the sandbox** — scripts reaching filesystem,
   network, environment, clock, randomness or credentials, or a binding that
   hands them out (§5.1, §5.6, §18). This is the single worst finding: it
   turns the sandbox into an exfiltration channel.
2. **Authorization gaps** — business logic in a handler, authorization only at
   discovery, use cases run as the gateway's service identity, a token
   forwarded to an upstream or slice, cross-tenant existence leaked (§4, §8,
   §18).
3. **Approval and replay integrity** — approvals bound to a prompt or tool
   list instead of the plan hash, missing single-use/expiry enforcement, no
   per-call runtime re-check, mutating calls without derived idempotency keys
   (§6.3, §5.6, §18).
4. **Untrusted input handling** — third-party descriptions forwarded to the
   model, annotations from third parties trusted, `untrusted_output` unset,
   output caps missing, bulk PII returned to the model (§4.1, §6.4, §9, §18).
5. **Sandbox resource limits missing** — no fuel/tick, wall, memory, call,
   output, or budget caps, or a limit that panics instead of failing closed
   (§5.4).
6. **Protocol hazards** — header/body mismatch not verified, CORS wildcard,
   size caps missing (§7).
7. **Contract drift** — hand-written schemas, incomplete ToolSpec fields,
   unnamed effect classes, mutating calls not idempotent (§4.1, §18).
8. **Observability and measurement** — audit fields absent, cost unmetered,
   tokens measured without accuracy (§12, Part2 §12–§14).
9. **Style and Rust discipline** — `unwrap` on untrusted data, `deny(warnings)`
   instead of a lints table, drift between wire and domain types (§13.2, §18).

Findings in tier 1 or 2 are **must fix**; a server is not shippable with them.

## 3. What to check in a tool adapter

- **The handler is an adapter only.** It validates args strictly
  (`deny_unknown_fields`, bounded sizes), builds the command, calls the use
  case with the caller's `RequestContext`, and maps the outcome. Discount
  logic, tenant resolution, or ownership checks inside the handler are §18
  defects — the slice's invariants are bypassed.
- **Outcomes map per §4.2.** Success → `structuredContent`;
  `Forbidden/NotFound/Conflict/Invalid/RateLimited` → tool execution errors
  with actionable, non-sensitive messages; infrastructure faults → protocol
  errors. Cross-tenant existence must return `NotFound`, never a conflict or
  permission error.
- **The spec is complete** (§4.1): name namespace-verb-shaped and stable, both
  schemas generated from types, a typed permission constant, an honest effect
  class and idempotency mode, sensitivity, `untrusted_output` when third-party
  text flows out, timeout and cost for paid APIs. In a raw MCP SDK server with
  no ToolSpec type, these fields live in the registration metadata or a side
  table; their absence is a finding, not a formatting preference.
- **Mutating tools** derive or require an idempotency key and pass it into the
  use case; duplicate calls are tested harmless.
- **Annotations are derived** from the spec's fields and are never read from
  another server's declarations.

## 4. What to check in the runtime and policy

- **No ambient authority**: the interpreter has no filesystem, network, env,
  clock, or randomness beyond host-bound helpers; the frozen clock is what
  makes replay sound (§5.1, §5.6).
- **No secrets in bindings the scripts see**; upstream credentials live
  host-side only.
- **Limits enforced at VM and process level**, and each breach ends with a
  typed error (`FuelExhausted`, `Timeout`, `MemoryLimit`, `CallBudget`,
  `OutputLimit`, `PolicyDenied`, `UpstreamFailure`, `ValidationFailed`) —
  never a panic, never a hang (§5.4).
- **Fresh state per execution**; a shared sandbox process across tenants is a
  defect regardless of language isolation (§18).
- **Plan-hash approvals**: dry-run plans carry the tool set, call-count upper
  bounds, argument templates and cost; the token binds plan + principal +
  expiry + single use; `run` re-checks policy per call and fails closed on any
  deviation; AST analysis is advisory only (§6.3).
- **Effect-class defaults** match §6.2 — `Destructive` and `Irreversible`
  always require a human; there is no allowlist for them.
- **Keys never exceed their creator**; every key has owner and expiry; no
  shared production credentials (§6.1).

## 5. What to check upstream

Per §9: descriptions curated (strip control/Unicode tricks, cap length),
admin-curated overrides in stubs, tool pins (name/schema/description hash)
with drift disabling the tool, SSRF-safe egress with per-tenant allowlists,
credentials only in bindings, `untrusted_output: true` by default for
upstream tools, stdio upstreams avoided or jailed, circuit breakers and typed
errors for failures. Third-party `readOnlyHint` annotations are untrusted
claims (§18).

## 6. Procedure

1. **Read first, run second.** Read the adapter/runtime/policy code fully
   before running anything. When a Rust toolchain is available, run
   `cargo clippy --all-targets --all-features` (with the config from
   `lints/`) and `cargo test` over the reviewed crate; note failures as
   findings, don't fix them. For a non-Rust server, run the project's own
   lint, typecheck and test commands instead, and map the contract fields onto
   its registration surface; a server that cannot carry them is itself a
   finding.
2. **Trace authority end to end.** For one representative mutating tool:
   identity → visibility → policy at plan time → policy per call → use-case
   authz → RLS. Any layer missing is a finding.
3. **Trace one untrusted byte.** Pick a third-party text field and follow it:
   output cap → `untrusted_output` marker → model-visible filter. If
   third-party text can reach the model unmarked or uncapped, it is a finding.
4. **Write the report** (section 7). Cite `file:line`, the rule it breaks with
   the playbook section, and give the smallest fix as a short code change. Do
   not rewrite the file.
5. **End with what is already right.** Name the contract rules the server
   follows correctly, so the reader calibrates the findings.

## 7. Report format

```markdown
# Review: <server or file>

Must fix
1. <finding> — <file:line> breaks <rule (playbook §N)>:
   <the smallest fix, as code>

Should fix
2. ...

Consider
3. ...

What the code already does well
- <contract rules it already follows>
```

Every finding gets a location, a rule citation, and a fix shown as code. Say
`playbook §5.5` when citing the sandbox hardening set, `§18` for the
anti-pattern table, and so on — the reader can look the rule up. Group
repeated issues (ten unwraps on untrusted args are one finding with a list of
lines). Mark dated protocol claims with `(verify)` where the playbook does.

## 8. Anti-pattern cheat sheet (playbook §18)

Reject in review: business logic in handlers or the gateway; dynamic SQL or
string interpolation from tool input inside a handler; third-party handlers
executed in-process with the host's credentials; authorizing only
at discovery; running tools as the gateway's service identity; forwarding the
user's token; ambient authority in scripts; interpreter language limits as the
only boundary; approving prompts instead of plan hashes; trusting third-party
annotations; unpinned upstream descriptions; bulk records or secrets to the
model; mutating calls without derived keys; one sandbox process across
tenants; Code Mode on for every model/tool; no kill switch or direct-mode
fallback; tokens measured without accuracy; `unwrap`/indexing on untrusted
data; hand-written schemas drifting from types.

See [`examples/review-mcp-server.md`](../../examples/review-mcp-server.md) for
a full worked report produced with this skill on a plausible server.
