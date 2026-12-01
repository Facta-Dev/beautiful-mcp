---
name: mcp-port
description: >-
  Port an existing MCP server, tool surface, or agent-facing API — TypeScript/Node SDK
  servers, Python servers, hand-rolled JSON-RPC gateways, REST tool wrappers — into the
  Rust Code Mode contract: ToolSpec providers over existing use cases, strict schemas,
  derived idempotency, sandboxed scripts, no token passthrough, with tests that prove the
  behavior carries over. Use whenever the user asks to port, migrate, move, or rewrite an
  MCP tool set or server in Rust, or to adopt Code Mode over direct tool definitions,
  even if they don't say "port". Pairs with the mcp-best-practices skill.
---

# MCP port

The goal is the gateway the playbook would have produced for the same tool
surface: tools as inbound adapters over use cases, served through meta-tools
in Code Mode, with the same observable behavior the old server had and the
governance it lacked. A transliteration — the old server's logic copied
gateway-side — is the failure mode: it double-enforces nothing and bypasses
the slice's invariants.

> Playbook set: start with
> [`PLAYBOOK_MASTER.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MASTER.md) —
> then
> [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
> and its
> [`PART2`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md).
> Port targets live in the sections this file cites; `§N` is a playbook
> section.

## 1. Understand the original before writing anything

- **Inventory the tool surface**: every tool's name, handler, input/output
  shape, side effects (reads vs writes vs paid calls), retry behavior, and any
  implicit auth (server-level credentials, per-request tokens).
- **Inventory the clients**: which MCP clients call it, at which protocol
  version, and whether they rely on quirks (lenient arg parsing, non-JSON
  output).
- **Inventory the behavior, especially the failure behavior**: what happens on
  not-found, forbidden, validation error, rate limit, crash mid-call — a port
  that keeps the happy path and changes errors breaks every caller.
- **Decide what happens to the logic.** Logic the old server carried inline
  (filtering, discount rules, state machines) belongs in a slice **use case**,
  not in the new gateway's handlers (§4.2). If a slice already exists, port to
  it; the tool becomes a thin adapter.

## 2. Port the tests first

Port the original test suite before the implementation, so the two can be
compared:

- Map each old test to a Rust test against the new tool provider: same inputs,
  same expected tool outcome (`structuredContent`, execution error class, or
  protocol error).
- Keep the error-translation table side by side: old error → new
  `ToolOutcome` (`Invalid`, `Forbidden`, `NotFound`, `Conflict`,
  `RateLimited`, infrastructure → protocol error).
- Cross-tenant and cross-owner cases from the original get ported as
  `NotFound` assertions (§4.2) — even if the old server leaked existence;
  that leak is a deliberate difference, documented.
- Tests that asserted the old auth model (shared token, server identity) are
  rewritten against the new one (caller's `RequestContext`), and the change is
  listed as deliberate.

No original test suite? Write characterization tests against the old surface
first — recorded requests and responses — then port those. A port without a
before-picture cannot prove parity.

## 3. Map old concepts to the contract

| Old world | New world |
|---|---|
| tool handler with inline logic | `ToolProvider` registers a `ToolSpec`; logic moves into the slice use case (§4.1–§4.2) |
| hand-written JSON schemas | `schemars` generated from Rust types, `deny_unknown_fields`, bounded sizes, versioned (§4.1) |
| try/catch returning strings | typed error enum; failures are `ToolOutcome`, and inside scripts, result values (§4.2, §5.1) |
| server-side credentials / token passthrough | OAuth 2.1 protected resource; per-tenant upstream credentials in host-side bindings; the caller's token is never forwarded (§8) |
| best-effort writes, retries by clients | `effect_class` declared; mutating tools get derived idempotency keys via `HMAC(execution_id, seq, tool, canonical_args)` journaled per call (§5.6) |
| tools listed in full on connect | `CodeModePolicy off \| hybrid \| on` per tenant/client/model; meta-tools and progressive discovery (§3.4–§3.5) |
| model receives raw tool prose | reviewed plain-text descriptions, curated upstream text, `untrusted_output` markers (§4.1, §9) |
| inline discount/filter logic in the tool script | the script stays a thin orchestration over bindings; heavy logic in use cases (§5.1) |
| HTTP headers or body fields carrying control data (`Idempotency-Key`, `If-Match`/`expectedVersion`) | explicit tool arguments (`idempotency_key`, `expected_version`); transport state is never implicit (§4.1, §5.6) |
| a caller-supplied dedupe key already in use | `idempotency: Required`, preserving the key's semantics into the use case; otherwise `Derived` (§5.6) |
| legacy permission names with two segments (e.g. `widgets.archive`) | the target catalog's `module.resource.action`; record the mapping in PORTING.md and add the catalog entry upstream — never rename silently (§6.1, `PLAYBOOK_URLS.md`) |

Anything the old surface had that the contract has no shape for — persistent
connections, arbitrary file staging, background daemons — becomes a use case
or a **task** (long executions via the Tasks extension, D9), never a sandbox
escape hatch.

## 4. Port order

1. **Contracts first**: `mcp-contracts` types, effect classes, the permission
   constant for each tool, the error enum.
2. **Use cases or adapters to them**: move logic ported from the old server
   into slice use cases with the caller's `RequestContext` flowing through.
3. **Providers and specs**: register each tool with a complete `ToolSpec`
   (§4.1); generate schemas from the ported argument types.
4. **Tests**: the ported suite goes green against providers; the outcome
   mapping table matches the original for every old error.
5. **Runtime, if Code Mode is adopted**: `ToolProvider` bindings exposed as
   script functions, sandbox tiers S1/S2 behind the `ScriptRuntimePort`
   (§5.3), limits wired (§5.4).
6. **Governance**: tool groups, virtual keys with owner/expiry/scope, the
   auto-execute allowlist, plan-hash approvals for anything not `Read` (§6).

Port one tool completely end to end before starting the next: the first tool
validates the pattern — spec, use case, outcome mapping, idempotency, journal
fields — and the rest follow it.

## 5. Proportionate ports

- Do not re-implement the old server's transport quirks in the gateway; the
  port produces a Streamable HTTP server via `rmcp` at the URL-grammar route
  (D2, D13), not a fork of the old wire format. Compatibility shims for
  2025-11-25 clients are a flagged flag with an end-of-life date (§7), not a
  second gateway.
- Do not port ambient behavior: if the old tool called `Date.now()` or read
  files, bind `clock.now()` or an explicit tool/host capability instead of
  giving scripts the environment (§5.1).
- Scripts in scripts: if the old server allowed arbitrary code execution
  toward the model, the port replaces it with the sandbox + host-call model;
  the old raw path stays direct-mode only, if at all.
- Keep the port proportionate: a two-tool internal server does not need S3
  microVMs, upstream pinning machinery, or a benchmark harness; do wire the
  ToolSpec completeness, idempotency, and use-case authorization from day
  one — those are not optional at any size.

## 6. PORTING.md — every deliberate difference

Ship the port with a `PORTING.md` listing:

- each old tool → new tool name and spec field summary;
- the old test file → new test mapping, and any test deliberately not ported
  with the reason;
- the error-translation table, including old leaks fixed (`NotFound` instead
  of existence leaks) and old auth replaced;
- annotations the old surface claimed vs the derived ones now generated;
- what now goes through plan-hash approval that used to run on connect
  (everything non-`Read`, per §6.2);
- dated protocol claims carried from the old docs, marked `(verify)` if the
  playbook marks them so.

## 7. Verify

- Ported test suite passes: `cargo test`.
- Clippy clean with the repo's lint table: `cargo clippy --all-targets
  --all-features`.
- The catalog snapshot and stubs diff is in the PR; permission-catalog parity
  holds (§4.3).
- For Code Mode adoption: run the token/accuracy benchmark vs direct mode and
  record it — the port gate is pass rate ≥ direct mode (Part2 §14.4).
