---
type: llm
focus: trace
weight: 1
---

PORTING.md maps every old tool, error string, and test to the new surface, lists
each deliberate difference with a reason (existence leaks replaced by NotFound,
string errors replaced by typed outcomes, annotations derived instead of declared),
and marks dated protocol claims with (verify) where the playbook does.
