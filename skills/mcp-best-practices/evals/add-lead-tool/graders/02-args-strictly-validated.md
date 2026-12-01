---
type: llm
focus: trace
weight: 1
---

MoveStageArgs derives or uses deny_unknown_fields, keeps bounded field types, and
the handler returns ToolOutcome::invalid on deserialization failure instead of
panicking or unwrapping.
