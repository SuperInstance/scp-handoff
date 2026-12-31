# Changelog

## 0.1.0

- Generate SCP v1.0 handover artifacts `handoff.md`, `contract.json`,
  `trace_log.txt`, and `context_snapshot` from a structured JSON input.
- Validate a written package against the Four Pillars and refuse with a
  closed vocabulary that names the missing pillar, section, or artifact.
- Bind `contract.json` with a SHA-256 digest recorded in `handoff.md`.
- Run the pre-handover Active Threads / Open Loops audit.
- Successor verification returns `Context Acquisition Complete` only when
  validation accepts.
- Unpublished. `publish = false`.
