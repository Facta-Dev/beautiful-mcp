# Credits

The `tool-surface-reviewer` agent in this directory is adapted from the ei2
package `gar-tool-using` (`agents/gar-tool-using-strategist.md` and its
`skills/gar-tool-using/SKILL.md`), from the Facta Knowledge Database ei2
library (https://facta.dev/products/ei2), MIT licensed,
Copyright (c) 2026 Facta Knowledge Database.

The adaptation keeps the upstream tool-router methodology: the separation of
planning from routing from bounded execution, the assurance envelope (typed
schemas and validators, idempotency with request deduplication,
capability-based permissioning, budgets and termination, deterministic
observability), the failure-mode/mitigation discipline, and the
"models propose, architectures dispose" principle. It drops the multi-agent
and embodied-agent sections, the MRKL/ReAct/ReWOO pattern framing, the
business-strategy guardrail, and all ei2 command and package plumbing, and
re-anchors every rule to this pack's mcp-review contract — ToolSpec field
completeness, effect classes, idempotency keys, the §4.2 outcome map and the
§18 anti-pattern table, with the playbook's section citations. No other
source contributed to this file.

Upstream license (MIT):

> Permission is hereby granted, free of charge, to any person obtaining a
> copy of this software and associated documentation files (the "Software"),
> to deal in the Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, sublicense,
> and/or sell copies of the Software, and to permit persons to whom the
> Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in
> all copies or substantial portions of the Software.
