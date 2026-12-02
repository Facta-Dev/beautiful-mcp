# MEMORY.md — beautiful-mcp

Durable operational memory for this repo: decisions, constraints and
pointers. One fact per line under the right heading; no transcripts, no
secrets.

## Protocol

This repo follows the memory-ops rule (`.claude/rules/memory-ops.md`):
for structural questions consult the indexes before grep/read — CodeGraph
(`.codegraph/`, `codegraph explore "<question>"`) and Graphify
(`graphify-out/graph.json`, `graphify query "<question>"`). The
knowledge-sync hook keeps both fresh after edits.

## Decisions

- Skills pack, not the 16-crate product: three published skills teach and
  enforce the Rust MCP + Code Mode contract; no `mcp.json`, no gateway server,
  no mcp/ directory ships here.
- Source of truth is the playbook repo, not this repo:
  `PLAYBOOK_MCP_CODE_MODE_RUST.md` + `PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md`
  (reviewed 2026-11-19); skill sections cite playbook sections, and dated
  protocol claims carry the playbook's `(verify)` marks.

## Constraints

- SKILL.md bodies stay under 500 lines; longer material goes to `references/`
  digests (8–16 KB each), all linked from the skill.
- `lints/check/` keeps its copy of `lints/lints.toml` byte-identical;
  `scripts/check-lints.sh` fails on drift.
- Rust blocks in README, CONTRIBUTING, `examples/`, and the skills must
  compile or carry a skip reason in `scripts/examples.json` (first_line pins
  block order).
- Four gates green before push: `check-skill.py`, `check-examples.py`,
  `check-lints.sh`, `python3 -I -m unittest discover -s tests -t .`.

## Pointers

- Playbooks: `ai-coding-playbook/PLAYBOOK_MCP_CODE_MODE_RUST.md` (+`_PART2`).
- Sibling with the stricter checker guards: `beautiful-cli/scripts/`.
- Eval layout: `case.yaml` (`schema_version`, `name`, `expected_outcome`),
  `prompt.md` (tags/max_turns/timeout_seconds), `graders/NN-slug.md`
  (type/focus/weight), `files/` + `place-files.sh`.
