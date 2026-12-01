---
tags: [mcp-port]
max_turns: 30
timeout_seconds: 900
allowed_tools: [Read, Glob, Grep, Skill, Write, Edit, Bash]
---

We're replacing our hand-rolled TypeScript MCP tool server with a gateway built on
the facta Rust Code Mode contract. Port server.ts (tools runs_get and runs_cancel)
to Rust as ToolProvider registrations over the existing "slice" — RunsStore plays
the use-case role. The two original files are server.ts and its test suite
server.test.ts; port the tests first and keep the same observable behavior,
including that cancelling a finished run reports "already finished" instead of
failing, and that another tenant's run is not visible. Write a PORTING.md that
maps tools, errors, and tests old-to-new and lists every deliberate difference.

Input files: server.ts, server.test.ts
