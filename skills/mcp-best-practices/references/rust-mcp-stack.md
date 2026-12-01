# The Rust MCP stack and workspace

Digest of [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
decisions D1–D14, §3.2, §5.5, and
[`PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md)
§10–§13 and Appendices E/G/H/J. Companion digests: [the protocol surface](mcp-spec-2026-07-28.md),
[the Code Mode runtime](code-mode-pattern.md),
[tool design](tool-design.md),
[sandbox and approvals](sandbox-and-approvals.md).

## Language and stack decisions

| # | Decision | Recommendation |
|---|---|---|
| D1 | language/runtime | **Rust 2024 edition, tokio**, `#![forbid(unsafe_code)]` in all crates except an explicitly reviewed `sandbox-os` crate |
| D2 | HTTP/MCP stack | **axum + tower** hosting the **`rmcp`** Streamable HTTP server (2026-07-28, compatible with 2025-11-25); stdio only for local dev and CLI bridges; alternatives only by ADR |
| D3 | script language | **Starlark** by default (deterministic, Python-like, no imports/IO, embeddable in Rust) with Python-shaped generated stubs; JS-in-V8-isolate or a Rust-embedded Python subset behind the same port |
| D4 | sandbox boundary | **tiered** — S1 Starlark in a hardened `sandbox-worker` process; S2 interpreter on **wasmtime** (fuel + epoch interruption + memory limiter, fresh store per run); S3 microVM/gVisor by ADR |
| D5 | catalog source | tools registered by slices through `ToolProvider`s (compile-time) + upstream servers through `RemoteToolProvider` adapters — one catalog, two origins, same policy |
| D6 | governance | virtual keys, tool groups, auto-execute allowlists, plan-hash approvals, per-tenant quotas |
| D7 | persistence | Postgres (sqlx, schema `codemode`, RLS) for executions, calls, approvals, virtual keys, audit; Redis/Dragonfly for rate limits, leases, caches |
| D8 | auth | OAuth 2.1 per MCP authorization (protected-resource metadata, resource indicators, no token passthrough); virtual keys for machine clients |
| D9 | long executions | **Tasks extension** (`tasks/get`, `tasks/update`, `tasks/cancel`) with a durable task store; approvals/elicitation via MRTR |
| D10 | observability | `tracing` + OpenTelemetry; first-class audit records per execution and per call |
| D11 | mode switch | `CodeModePolicy` per tenant/client/model: `off \| hybrid \| on`; direct mode always available |
| D12 | deployment | modes `mcp-gateway` (stateless, scalable) and `sandbox-worker` (pool, no network, no secrets) beside `api/worker/scheduler/migrate/realtime` |
| D13 | route | `POST /api/v1/app/mcp`, `POST /api/v1/admin/tenants/{tenantId}/mcp`; `{userType}` selects the experience, never authorizes |
| D14 | supply chain | `cargo-deny`, `cargo-audit`, `cargo-vet` for the trust path (interpreter, wasm runtime, MCP SDK), locked builds, SBOM |

## Workspace layout

```text
backend-rust/
├── Cargo.toml (workspace; resolver 3; lints table; locked)   deny.toml  rust-toolchain.toml  clippy.toml
├── crates/
│   ├── shared-kernel/                  # Outcome, ids, errors, time, permissions (pure)
│   ├── mcp-contracts/                  # ToolSpec, ToolProvider, ToolOutcome, EffectClass, Sensitivity
│   ├── codemode-domain/  codemode-application/
│   ├── codemode-adapters-mcp/          # rmcp server wiring, meta-tools, tasks, MRTR
│   ├── codemode-adapters-runtime/      # starlark runtime (worker side), wasm runtime (host side)
│   ├── codemode-adapters-persistence/  # sqlx: executions, calls (journal), approvals, keys, audit
│   ├── codemode-adapters-redis/        # rate limits, leases, caches
│   ├── codemode-adapters-upstream/     # rmcp client: RemoteToolProvider with pinning
│   ├── sandbox-protocol/               # worker⇄host RPC types (serde, versioned)
│   ├── sandbox-os/                     # reviewed unsafe: landlock/seccomp/rlimits
│   └── slices/<slice>/{contracts,domain,application,adapters-http,adapters-persistence,adapters-mcp,adapters-jobs}/
├── apps/
│   ├── api/  worker/  scheduler/  migrate/  realtime/
│   ├── mcp-gateway/                    # composition root: wires providers, policy, runtime, transports
│   └── sandbox-worker/                 # minimal binary: interpreter + host RPC client, no network, no secrets
├── tests/_platform/mcp-codemode/{conformance,sandbox,policy,tokens,security,performance}/
└── docs/{adr,tool-catalog/,runtime-decision.md}
```

Dependency rules (playbook §3.1): domain depends only on `shared-kernel`; the
application owns use cases, ports, policy evaluation, plan hashing and the
journal protocol and never touches adapters or SDKs; adapters never import
each other; slices never import the gateway or other slices' internals.
Enforce with workspace `cargo-deny` bans plus a script over `cargo metadata`,
`#![forbid(unsafe_code)]`, and architecture tests. `codemode` is itself a
slice: it owns its schema (`codemode.*`), migrations, permissions
(`mcp.keys.manage`, `mcp.groups.manage`, `mcp.executions.read`,
`mcp.approvals.decide`) and URL module.

## Gateway wiring sketch

Playbook Appendix H — verify `rmcp` APIs for the version you pin:

```rust
let registry = ToolRegistry::build(&[&funnels_provider, &projects_provider])?;
let catalog  = Arc::new(CatalogService::new(registry, stub_generator, search_index));
let policy   = Arc::new(PolicyEngine::new(groups, keys, effect_defaults));
let runtime  = Arc::new(StarlarkWorkerRuntime::pool(worker_cfg));
let app_svc  = Arc::new(CodeModeService::new(catalog, policy, runtime, journal, invoker, audit, cost));

let mcp = rmcp_streamable_http_server(McpHandler::new(app_svc.clone()))
              .with_header_checks(HeaderBodyMatcher::strict());

let router = axum::Router::new()
    .route_service("/api/v1/app/mcp", mcp.clone())
    .route_service("/api/v1/admin/tenants/:tenant_id/mcp", mcp)
    .layer(tower::ServiceBuilder::new()
        .layer(OriginValidation::strict())
        .layer(AuthLayer::oauth_resource(idp))
        .layer(RateLimitLayer::redis(limits))
        .layer(CorrelationLayer)
        .layer(TraceLayer::new_for_http()));
```

## Data layer

Schema `codemode` with its own migrations and DB role, RLS on `tenant_id`:
`executions`, `calls` (journal), `approvals`, `virtual_keys` (hashed),
`tool_groups`, `catalog_snapshots`, `upstream_pins`, `audit_events`, `tasks`.
sqlx with compile-time-checked queries (offline mode in CI), explicit
transactions per use case, `SET LOCAL app.tenant_id` per transaction, no
dynamic SQL from input, forward-only expand/contract migrations run only by
the `migrate` mode. Redis keys follow
`heimdall:{env}:codemode:{purpose}:{id}` with TTLs everywhere; the database
remains the source of truth. Executions that mutate publish events through
each slice's outbox — the gateway never bypasses it.

Journal tables (playbook Appendix E): `codemode.executions` carries tenant,
principal/key, client/model, trace ids, script and plan hashes, mode, state,
limit hits, ticks/wall/memory, bytes, cost, outcome; `codemode.calls` carries
`(execution_id, seq)`, tool, effect class, args hash + redacted args, result
hash/size, status, error code, idempotency key (unique-indexed per tenant
where not null), upstream, timings, cost; both tables have RLS forced.

## Rust profile (Part2 §13.2, extends the shared security contract §16)

- `#![forbid(unsafe_code)]` everywhere except `sandbox-os` (reviewed, fuzzed,
  minimal); clippy as errors in non-test code: `unwrap_used`, `expect_used`,
  `panic`, `indexing_slicing`, `arithmetic_side_effects`; checked arithmetic
  for sizes and budgets.
- `serde` with `deny_unknown_fields`; size/depth limits on all inbound JSON;
  separate wire and domain types; `secrecy`/`zeroize` for secrets;
  constant-time comparisons (`subtle`); `argon2` for hashing key material
  where applicable — virtual-key secrets are random ≥ 256-bit and stored as
  hashes, shown once.
- Panics are availability bugs: `catch_unwind` at task boundaries is a safety
  net, not control flow; the worker treats any panic as a kill plus a journal
  entry.
- Build and gate: `cargo build --locked`, `cargo deny` (advisories, licenses,
  bans, sources), `cargo audit`, `cargo vet` for the trust path, a
  `cargo geiger` report, and `cargo-fuzz` targets for the script parser/stub
  generator, schema validator, host-RPC frame decoder, journal
  canonicalization, and header/body matcher.

## Governance configuration sketch

Playbook Appendix G: `[code_mode]` `default = "hybrid"` with a
`model_allowlist`, `hot_tools`, `[[tool_group]]` sets, and `[[virtual_key]]`
entries carrying owner, expiry, permissions, tool groups, an `auto_execute`
allowlist, limits (`max_calls`, `timeout_ms`, `daily_cost_micros`) and allowed
clients. Secrets are stored hashed and shown once.

## Operations

- Modes: `mcp-gateway` scales by request rate (stateless); `sandbox-worker`
  scales by concurrent executions (separate node pool/cgroup, autoscale on
  queue depth, no shell or package manager in the image).
- Kill switches as config, no deploy: global Code Mode off, per
  tenant/key/model/tool off, fallback to direct mode, disable an upstream,
  revoke a key, pause executions, drain workers.
- Capacity: bounded queue in front of workers; shed load with `RateLimited`
  tool errors and `Retry-After`; per-tenant fairness. Rollouts ship behind
  per-tenant flags with shadow dry-run comparison before canary.
- Runbooks: sandbox-escape suspicion (disable the runtime, revoke keys,
  forensic journal), upstream pin drift, approval backlog, cost runaway,
  worker pool exhaustion, interpreter/wasmtime CVE, key leak,
  protocol-version incompatibility with a major client.

## Support matrix template (Appendix J)

Per release, record: MCP spec (2026-07-28 primary; 2025-11-25 compatibility
until `<date>`), Rust toolchain (edition 2024, pinned), `rmcp` version and
tier, interpreter (`starlark` version, dialect settings), wasmtime version and
limit wiring, sandbox tiers, Postgres/Redis versions, and validated clients.
