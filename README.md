<p align="center">
  <img src="assets/icon.png" alt="Beautiful MCP: a bracket-and-node glyph for the tool catalog" width="160">
</p>

# Beautiful MCP

Three standard [Agent Skills](https://agentskills.io) and a lints config that
teach coding agents to build, review, and port **MCP servers and Code Mode
runtimes in Rust**:

- **`mcp-best-practices`** loads whenever an agent adds an MCP tool, a
  ToolSpec, a meta-tool, a sandboxed runtime, or governance config, and steers
  it toward tools as inbound adapters, no ambient authority in the sandbox, and
  plan-hash approvals.
- **`mcp-review`** reviews an MCP tool surface, sandbox runtime, or governance
  config — a provider file, a policy engine, a diff — and writes a prioritized
  report where every finding cites the playbook rule it breaks and shows the
  fix.
- **`mcp-port`** ports an existing MCP server or tool surface — TypeScript/Node
  SDK servers, Python servers, hand-rolled JSON-RPC, REST tool wrappers — into
  the Rust Code Mode contract, porting the original tests first.
- **`lints/`** is a drop-in clippy configuration that enforces the
  machine-checkable Rust discipline the contract requires, with a harness that
  proves every lint fires.

They work with Claude Code, OpenAI Codex, GitHub Copilot, Cursor, Gemini CLI,
and any other agent that reads the Agent Skills format. The three skills teach
and enforce the Rust MCP + Code Mode contract; they are not the product itself
— no MCP server ships in this repository. Some agents in this pack are
Facta-Dev customizations of ei2 methodology agents
(https://facta.dev/products/ei2), used under their MIT license.

### Changelog

Every change to this repository is recorded in [CHANGELOG.md](CHANGELOG.md) — Keep a Changelog format, dated entries, newest first (see CLAUDE.md for the convention). Latest, in one line: the implementation registry was swept to the twenty-one-companion series (the Siblings list and cross-repo rule now count twenty-one, adding beautiful-devops-cli, beautiful-devops-extension and beautiful-devops-mobile), and the pack gained the `tool-surface-reviewer` agent — an ei2 methodology agent adapted to this pack's mcp-review contract.

## The playbooks

These skills are the runnable, machine-checked enforcement of the
[facta playbooks](https://github.com/Facta-Dev/ai-coding-playbook). Start with
[`PLAYBOOK_MASTER.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MASTER.md) — the catalog, precedence and
cross-playbook invariants — then read
[`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
and its
[`PART2`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md)
for this stack, and use this repository as the worked example. The set has the
master plus the platform playbooks indexed in the playbook set's README §3,
split into `_PART<n>` files where needed; the repository also ships thirteen
runnable kits (Go, Rust, Node.js, Python, Java, extension, desktop,
desktop-electron, React Native, Android, iOS, frontend, CLI), the
model-routing guide and the instruction-budget tooling. The shared contracts
(`PLAYBOOK_URLS.md`, `PLAYBOOK_TESTS.md`, `PLAYBOOK_SECURITY.md`,
`PLAYBOOK_AUDIT.md`, `PLAYBOOK_CLAUDE_CODE.md`) apply across the series.

This repository is one of the twenty-one implementations of the single playbook
set (the **1:n** series: `ai-coding-playbook` is the 1, the Beautiful
repositories are the n). It implements
`PLAYBOOK_MCP_CODE_MODE_RUST.md`; the playbook governs this repository, and
implementation gaps are reported upstream. The rule is in
[`PLAYBOOK_MASTER_PART3.md` §12](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MASTER_PART3.md).

Before this repository's build, review or port skills run, a system or change
is designed under [`PLAYBOOK_BLUEPRINT.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_BLUEPRINT.md): the user-scope
`blueprint` skill interviews, locks the stack, and hands off a self-contained
bundle naming this repository as the implementation.

## What the skills cover

Every rule in the skills is distilled from the playbook, and each section
cites the playbook section it restates:

- **Tools as inbound adapters.** A ToolSpec declares a schema, a required
  permission and an effect class, and calls a use case — nothing more; the
  `mcp-best-practices` skill carries the full field-by-field contract
  (`name`, `namespace`, `summary`, `description`, schemars-generated schemas
  with `deny_unknown_fields`, `required_permission`, `effect_class`,
  `idempotency`, `sensitivity`, `untrusted_output`, `timeout`, `cost`, and
  derived MCP annotations).
- **Progressive discovery.** `tools/list` under Code Mode carries only the
  meta-tools — `search_tools`, `read_tool_file`, `get_tool_docs`,
  `execute_tool_code`, `get_task` — so context cost tracks what the agent
  uses, not what exists.
- **The sandbox.** No filesystem, network, environment, clock, randomness or
  credentials unless explicitly bound; tiers S1 (hardened worker process),
  S2 (Wasm under wasmtime), S3 (microVM); limits enforced at VM and process
  level with typed errors (`FuelExhausted`, `Timeout`, `MemoryLimit`,
  `CallBudget`, `OutputLimit`, `PolicyDenied`, `UpstreamFailure`,
  `ValidationFailed`).
- **Governance.** Effect-class decision defaults, auto-execute allowlists,
  and plan-hash approvals: dry-run yields a plan, a human approves **that
  plan hash**, `run` re-checks policy per call and fails closed on any
  deviation. Single-use tokens bind plan, principal, expiry and use.
- **Journal, idempotency, replay.** Every tool call journaled append-only;
  mutating calls carry derived idempotency keys; executions replay without
  repeating effects.
- **Layered authorization.** Visibility filter → policy → per-call re-check →
  use-case authorization → RLS; cross-tenant existence returns `NotFound`;
  no token passthrough; upstream credentials stay in host-side bindings.
- **Untrusted third-party descriptions.** Curated, pinned, re-approved on
  drift; annotations from other servers are untrusted claims.
- **Direct/hybrid/Code Mode fallback** per tenant, client and model, and
  token-plus-accuracy measurement — a token saving that costs accuracy is a
  regression.
- **Rust discipline.** `#![forbid(unsafe_code)]` outside the reviewed
  `sandbox-os` crate, typed errors, strict deserialization, no panics on
  untrusted input, locked audited dependencies.

The dated protocol claims (MCP 2026-07-28, `rmcp` status, dialect options)
carry the playbook's `(verify)` marks — check the spec and the pinned crate
versions before relying on them.

## Agent kit (Claude Code)

This repo carries the `mcp` kit plane from
[`ai-coding-playbook`](https://github.com/Facta-Dev/ai-coding-playbook):
`.claude/agents`, `.claude/skills`, `.claude/commands`, and the
`model-routing:ollama` block in `CLAUDE.md`.

Verify or repair the wiring from the playbook checkout:

```
bash ai-coding-playbook/scripts/claude-kit/configure-repo.sh . --check
```

`configure-repo.sh` is idempotent, never deletes, and backs up
`.claude/settings.json` under `.claude/backups/` before any merge.

## Toolchain

The repository is built and maintained with the same code-intelligence and
token stack as the Beautiful series, installed and wired by
[`ai-coding-playbook`](https://github.com/Facta-Dev/ai-coding-playbook):

| Tool | Role in this repository |
| --- | --- |
| [Archify](https://github.com/tt-a1i/archify) | Generates the repository diagrams in `docs/architecture/` as explorable HTML, typed JSON and SVG exports. |
| [Graphify](https://github.com/Graphify-Labs/graphify) | Builds the queryable knowledge graph at `graphify-out/graph.json`; `/graphify` and `graphify query` answer cross-file questions. |
| [CodeGraph](https://github.com/colbymchenry/codegraph) | Indexes symbols into `.codegraph/`; `codegraph explore`, `impact` and `affected` answer structural questions before grep. |
| [RTK](https://github.com/rtk-ai/rtk) | Token-optimized shell proxy: a `PreToolUse` hook rewrites commands and `rtk gain` reports the savings. |
| [Open Code Review](https://github.com/Facta-Dev/open-code-review) | Runs the deterministic review pre-pass: `ocr delegate` selects the reviewable files and rules, and `ocr review` adds line-level findings with a per-run model tier. |
| [claudectx](https://github.com/Horilla/claudectx) | Audits what the context loads and what it costs; `npx claudectx analyze` is read-only. |
| [Codebase Memory MCP](https://github.com/DeusData/codebase-memory-mcp) | Optional second code graph over MCP, with the startup timeouts its large binary needs. |
| [Understand Anything](https://github.com/Egonex-AI/Understand-Anything) | Codebase-comprehension plugin: layers, guided tours and the knowledge-graph dashboard. |
| [claude-code-cli-cost-tracker](https://github.com/Facta-Dev/claude-code-cli-cost-tracker) | Stop-hook accounting: per-model token totals, with USD, land in `.claude/costs.json`. |

`scripts/hooks/knowledge-sync.sh` runs `codegraph sync` and `graphify update`
after an edit and when a response ends; `scripts/hooks/cost-sync.sh` bills the
session. The `memory-ops` rule in `.claude/rules/memory-ops.md` makes the order
explicit: CodeGraph and Graphify before grep, the repository `MEMORY.md` before
re-deriving history. The indexes and the cost file are local to the checkout and
gitignored; nothing here is imported by the product build.

Install reference and the verified versions: [`PLAYBOOK_INSTALL.md` §4.2](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_INSTALL.md#42-code-intelligence-and-token-tools) and the [playbook README §4.4](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/README.md#44-the-ai-toolchain).

## Install

Each skill is a folder under `skills/`: `mcp-best-practices/`, `mcp-review/`,
and `mcp-port/`. Every option below puts those folders where your agent looks
for skills. Install all three; the review and port skills lean on the
best-practices skill for the contract.

### Any agent, one command

The [`skills`](https://github.com/vercel-labs/skills) installer supports most
agents (Node 22.20 or later):

```bash
npx skills add Facta-Dev/beautiful-mcp
```

Add `-g` to install for your user instead of the current project, or
`-a <agent>` to pick an agent, such as `-a codex` or `-a cursor`.

### Claude Code

Install it as a plugin so updates arrive with one command:

```bash
claude plugin install beautiful-mcp --marketplace Facta-Dev/beautiful-mcp
```

Inside a session, the same thing is:

```
/plugin marketplace add Facta-Dev/beautiful-mcp
/plugin install beautiful-mcp@beautiful-mcp
```

This installs all three skills. They appear as
`/beautiful-mcp:mcp-best-practices`, `/beautiful-mcp:mcp-review`, and
`/beautiful-mcp:mcp-port`, though you rarely need to call them, since they
trigger on their own. To try it for one session without installing, clone the
repo and run `claude --plugin-dir ./beautiful-mcp`.

### OpenAI Codex

Install it as a plugin:

```bash
codex plugin marketplace add Facta-Dev/beautiful-mcp
codex plugin add beautiful-mcp@beautiful-mcp
```

This installs all three skills as `beautiful-mcp:mcp-best-practices`,
`beautiful-mcp:mcp-review`, and `beautiful-mcp:mcp-port`. The same package
works in the ChatGPT desktop app.

### GitHub Copilot

With GitHub CLI 2.90 or later:

```bash
gh skill install Facta-Dev/beautiful-mcp mcp-best-practices
gh skill install Facta-Dev/beautiful-mcp mcp-review
gh skill install Facta-Dev/beautiful-mcp mcp-port
```

This installs into the current project by default. Add `--scope user` to
install for your user, or `--agent <name>` to install for a different agent.

### Gemini CLI

```bash
gemini skills install https://github.com/Facta-Dev/beautiful-mcp --path skills/mcp-best-practices
gemini skills install https://github.com/Facta-Dev/beautiful-mcp --path skills/mcp-review
gemini skills install https://github.com/Facta-Dev/beautiful-mcp --path skills/mcp-port
```

### Cursor or anything else: copy the folder

Clone the repo and copy the three skill folders into your agent's skills
directory. Most agents now read the shared `.agents/skills/` location:

```bash
git clone https://github.com/Facta-Dev/beautiful-mcp
mkdir -p ~/.agents/skills
cp -R beautiful-mcp/skills/mcp-* ~/.agents/skills/
```

| Agent | User directory | Project directory |
|---|---|---|
| Claude Code | `~/.claude/skills/` | `.claude/skills/` |
| OpenAI Codex | `~/.agents/skills/` | `.agents/skills/` |
| GitHub Copilot | `~/.copilot/skills/` or `~/.agents/skills/` | `.github/skills/` or `.agents/skills/` |
| Cursor | `~/.cursor/skills/` or `~/.agents/skills/` | `.cursor/skills/` or `.agents/skills/` |
| Gemini CLI | `~/.gemini/skills/` or `~/.agents/skills/` | `.agents/skills/` |

Claude Code does not read `.agents/skills/`, so use its own directory or the
plugin. Restart the agent if the skill doesn't show up right away.

### claude.ai

claude.ai takes one zip per skill, with the skill folder as the zip root:

```bash
cd skills
zip -r ../mcp-best-practices.zip mcp-best-practices -x '*.DS_Store' -x '*/evals/*'
zip -r ../mcp-review.zip mcp-review -x '*.DS_Store' -x '*/evals/*'
zip -r ../mcp-port.zip mcp-port -x '*.DS_Store' -x '*/evals/*'
```

Upload each under **Customize > Skills**. Code execution must be enabled
first.

## Reviewing an MCP server

Ask your agent to review a provider file, a runtime adapter, a governance
config, or a diff — for example "review this tool provider" or "is this MCP
gateway governed right?". The `mcp-review` skill ranks authorization and
ambient-authority findings above style, cites `file:line` and the playbook
section for every finding, shows each fix as a short code change, and ends
with what the code already does well.

[`examples/review-mcp-server.md`](examples/review-mcp-server.md) is a full
worked review the skill produced for a provider assembled from the eval-case
fixture patterns.

## Enforcing the rules with clippy

The skills teach the rules; the lints keep them from slipping back in. Copy
[`lints/clippy.toml`](lints/clippy.toml) next to your `Cargo.toml` and paste
the `[lints]` block from [`lints/lints.toml`](lints/lints.toml) into it, then
run:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

It flags `unwrap()` outside tests, `unsafe` blocks without a `// SAFETY:`
comment, `#[allow]` without a reason, any `bool` function parameter, silent
lossy `as` casts, missing `# Errors` and `# Panics` docs, `assert!` without a
message, exported enums that aren't `#[non_exhaustive]`, and leftover `dbg!`
and `todo!`. Lints marked `[lib]` in the file are for libraries, and
applications can drop them.

Every lint in the table is proven to fire. [`lints/check/`](lints/check/src/lib.rs) is a small crate
with one deliberate violation per lint, and this script runs clippy on it from
the repo root:

```bash
bash scripts/check-lints.sh
```

It fails if a lint stops firing, if something unexpected fires, or if the
check crate's copy of the table drifts from `lints/lints.toml`.
`allow_attributes` and `allow_attributes_without_reason` need
`rust-version = "1.81"` or later, because clippy switches them off for crates
that can't use `#[expect]`.

## Layout

```
beautiful-mcp/
├── .claude-plugin/
│   ├── plugin.json         Claude Code plugin manifest
│   └── marketplace.json    lets this repo act as its own marketplace
├── .agents/plugins/
│   └── marketplace.json    the same, for Codex
├── plugin.json             Codex and ChatGPT plugin manifest
├── assets/icon.png         plugin icon for Codex and ChatGPT
├── skills/
│   ├── mcp-best-practices/   writing skill, with playbook digests in references/
│   ├── mcp-review/           review skill
│   └── mcp-port/             porting skill
├── lints/
│   ├── lints.toml            [lints] block for Cargo.toml
│   ├── clippy.toml           clippy thresholds
│   └── check/                one deliberate violation per lint
├── scripts/
│   ├── check-skill.py        validates skills, evals, and manifests
│   ├── check-lints.sh        proves every lint in the table fires
│   ├── check-examples.py     compiles every Rust example in the docs
│   ├── examples.json         context that lets fragment examples compile
│   ├── package-openai-plugin.py   builds the ChatGPT / Codex directory ZIP
│   └── hooks/                Claude Code kit hooks (cost sync, guard, graph sync)
├── examples/
│   └── review-mcp-server.md  a full worked review report
├── tests/                    the gates, tested
├── CHANGELOG.md
├── CONTRIBUTING.md
├── PRIVACY.md
└── README.md
```

## Testing the skills

`skills/*/evals/` holds one test case per skill in the layout
`claude plugin eval` reads: a tool-authoring task following an existing
provider (`mcp-best-practices`), a review of a provider with planted contract
violations (`mcp-review`), and a port of a TypeScript tool server with its
original test suite (`mcp-port`). Each case has the prompt, a description of a
good result, and one assertion per file under `graders/`. Run a case with and
without the skill from the skill's directory:

```bash
claude plugin eval . --allow-tools Write,Edit,Bash --scaffold
```

These are real model runs and are billed.

## Updating

Edit the skill, bump `version` in both `.claude-plugin/plugin.json` and
`plugin.json` (the checker fails if they differ), commit, and push. Claude
Code plugin users pick up the new version with:

```bash
claude plugin update beautiful-mcp
```

Codex users refresh the marketplace with:

```bash
codex plugin marketplace upgrade beautiful-mcp
```

Anyone who copied the folder or used an installer re-runs the install
command. Record each release in [CHANGELOG.md](CHANGELOG.md).

Validate before pushing:

```bash
python3 scripts/check-skill.py
python3 scripts/check-examples.py
bash scripts/check-lints.sh
python3 -I -m unittest discover -s tests -t .
claude plugin validate .
```

To publish a release to the ChatGPT / Codex Plugins Directory, build the
upload:

```bash
python3 scripts/package-openai-plugin.py
```

This writes `dist/beautiful-mcp-<version>.zip` with the manifest, the skills
and their references, the icon, the license, and the privacy policy, but not
the eval cases. Upload it at
[platform.openai.com/plugins](https://platform.openai.com/plugins) from a
verified developer account, as described in OpenAI's
[submission guide](https://developers.openai.com/plugins/deploy/submission).

## Contributing

Issues and pull requests are welcome. Every rule needs a source; see
[CONTRIBUTING.md](CONTRIBUTING.md) for how to propose a rule, report a review
false positive, or add an eval case.

## Sources and attribution

The guidance in the skills is a synthesis of
[`PLAYBOOK_MCP_CODE_MODE_RUST.md`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST.md)
and its
[`PART2`](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md),
written for this project; the digests in
`skills/mcp-best-practices/references/` restate the playbook in condensed form
and link back to it. Read the playbook for the full reasoning. The skill text,
the digests, the check scripts, and the icon generator in this repository are
MIT licensed (see [LICENSE](LICENSE)).

## Siblings

Beautiful MCP is part of the Beautiful series for the facta playbooks, the
21 implementations of [ai-coding-playbook](https://github.com/Facta-Dev/ai-coding-playbook):
[beautiful-android](https://github.com/Facta-Dev/beautiful-android),
[beautiful-cli](https://github.com/Facta-Dev/beautiful-cli),
[beautiful-cli-rust](https://github.com/Facta-Dev/beautiful-cli-rust),
[beautiful-desktop-gpui](https://github.com/Facta-Dev/beautiful-desktop-gpui),
[beautiful-devops](https://github.com/Facta-Dev/beautiful-devops),
[beautiful-devops-cli](https://github.com/Facta-Dev/beautiful-devops-cli),
[beautiful-devops-extension](https://github.com/Facta-Dev/beautiful-devops-extension),
[beautiful-devops-frontend](https://github.com/Facta-Dev/beautiful-devops-frontend),
[beautiful-devops-mobile](https://github.com/Facta-Dev/beautiful-devops-mobile),
[beautiful-electron](https://github.com/Facta-Dev/beautiful-electron),
[beautiful-extension](https://github.com/Facta-Dev/beautiful-extension),
[beautiful-go](https://github.com/Facta-Dev/beautiful-go),
[beautiful-ios](https://github.com/Facta-Dev/beautiful-ios),
[beautiful-j2ee](https://github.com/Facta-Dev/beautiful-j2ee),
[beautiful-nodejs](https://github.com/Facta-Dev/beautiful-nodejs),
[beautiful-python](https://github.com/Facta-Dev/beautiful-python),
[beautiful-qt](https://github.com/Facta-Dev/beautiful-qt),
[beautiful-react](https://github.com/Facta-Dev/beautiful-react),
[beautiful-react-native](https://github.com/Facta-Dev/beautiful-react-native),
[beautiful-rust](https://github.com/Facta-Dev/beautiful-rust).

The playbook is the normative 1 in the 1:n series; this repository is one of the
21 implementations, and every sibling ships the same three-skill shape.

## Architecture diagrams

<p align="center">
  <a href="docs/architecture/c4-containers.html">
    <img src="docs/architecture/c4-containers.svg" alt="Beautiful MCP system boundary: the delivery side with three Agent Skills, the clippy drop-in and the CI gates, the facta playbook as the source of the contract, and the taught gateway inside with the MCP gateway, sandbox runtime, governance, journal and catalog">
  </a>
</p>

Eight diagrams generated with [Archify](https://github.com/tt-a1i/archify) into
`docs/architecture/`: standalone explorable HTML, its typed JSON source, and an SVG
export - never hand-drawn:

| Diagram | Type | What it shows | SVG |
|---|---|---|---|
| [c4-containers](docs/architecture/c4-containers.html) | architecture | The system boundary: the delivery side (Agent Skills, the clippy drop-in, the CI gates), the facta playbook as the source, and the taught gateway inside (MCP gateway, sandbox runtime, governance, journal and catalog) | [svg](docs/architecture/c4-containers.svg) |
| [services-slices](docs/architecture/services-slices.architecture.html) | architecture | What ships here (skills, lints, scripts, tests) against the taught workspace shape: `skills/<skill>/`, the `mcp-contracts` digest, the `adapters-mcp` slice, the `codemode-*` modules and the sandbox crates | [svg](docs/architecture/services-slices.architecture.svg) |
| [auth-algorithm](docs/architecture/auth-algorithm.workflow.html) | workflow | The trust and approval algorithm: the visibility filter, `dry_run` yields a plan, a human approves the plan hash, `run` re-checks policy per call, the use case authorizes, RLS filters rows, all failing closed | [svg](docs/architecture/auth-algorithm.workflow.svg) |
| [outbox-algorithm](docs/architecture/outbox-algorithm.workflow.html) | workflow | The journal, idempotency and replay algorithm: canonicalize the call, derive the idempotency key, check the journal, run the use case and append the entry, or serve a replay from the journal with no duplicate effects | [svg](docs/architecture/outbox-algorithm.workflow.svg) |
| [auth-sequence](docs/architecture/auth-sequence.sequence.html) | sequence | One governed tool call in time across the model, the MCP gateway, the principal, the policy engine, the human approver, the use case and the RLS database | [svg](docs/architecture/auth-sequence.sequence.svg) |
| [outbox-sequence](docs/architecture/outbox-sequence.sequence.html) | sequence | A mutating call in time across the Code Mode executor, the use case and the `codemode.calls` journal, with the replay path that serves a later caller from the recorded entry | [svg](docs/architecture/outbox-sequence.sequence.svg) |
| [database-dataflow](docs/architecture/database-dataflow.dataflow.html) | dataflow | The durable stores the contract names: host-side bindings, the policy engine's principal and virtual key, the append-only `codemode.calls` journal, the key registry and the tenant database under RLS | [svg](docs/architecture/database-dataflow.dataflow.svg) |
| [runtime-lifecycle](docs/architecture/runtime-lifecycle.lifecycle.html) | lifecycle | The Code Mode execution lifecycle: discover, `dry_run`, approve, run, the `ToolOutcome`, and the fail-closed, limit-hit and replay endings | [svg](docs/architecture/runtime-lifecycle.lifecycle.svg) |

The pack ships no runtime, so the auth and outbox roles are adapted honestly and both
diagrams say so in a legend card: **auth** is the plan-hash approval and layered
authorization a gateway enforces on every call, and **outbox** is the append-only journal
that makes mutating calls idempotent and replayable. Every component traces to real files
by path and line range, pinned at revision `61017a3a45778f92d1df2b92ee2eb16176450490`.

Regenerate the set after a structural change; cite file:line evidence; nothing under
`docs/` is imported by the build.

## License

MIT. See [LICENSE](LICENSE).
