---
paths:
  - "docs/architecture/**"
  - "src/**"
  - "lib/**"
  - "app/**"
  - "crates/**"
  - "internal/**"
  - "cmd/**"
  - "packages/**"
  - "Sources/**"
---

# Architecture diagrams: Archify

Diagrams under `docs/architecture/` are generated with the Archify skill, never
hand-drawn:

```bash
npx -y skills add tt-a1i/archify --skill archify --agent claude-code --global --copy --yes
```

- Every diagram is a pair: `docs/architecture/<name>.<type>.html` (explorable,
  dark/light, export) and `<name>.<type>.json` (the typed source). Keep both.
- Standard set: `c4-containers`, `services-slices`, `auth-sequence`,
  `auth-algorithm`, `outbox-sequence`, `outbox-algorithm`,
  `database-dataflow`, `runtime-lifecycle`. Add ERD, class or tree diagrams
  when the repository needs them.
- Source-backed only: cite file:line evidence; do not invent components.
- Regenerate after a structural change: a new module, route, workflow, table
  or deployment boundary.
- Documentation only: nothing under `docs/` is imported by the build.
