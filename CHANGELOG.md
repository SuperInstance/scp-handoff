# Changelog

## 0.1.1 — 2027-01-01

Prose hygiene patch. No code change. Present-tense unpublished claims
are corrected to publication truth: `scp-handoff` 0.1.0 is live on crates.io.
Historical build-session measurements and dated HTTP 404 records stay.
`src/` and `tests/` are unchanged.

## 0.1.0

- Generate SCP v1.0 handover artifacts `handoff.md`, `contract.json`,
  `trace_log.txt`, and `context_snapshot` from a structured JSON input.
- Validate a written package against the Four Pillars and refuse with a
  closed vocabulary that names the missing pillar, section, or artifact.
- Bind `contract.json` with a SHA-256 digest recorded in `handoff.md`.
- Run the pre-handover Active Threads / Open Loops audit.
- Successor verification returns `Context Acquisition Complete` only when
  validation accepts.
- Unpublished at the 0.1.0 session. `publish = false` at that session. Subsequently published on crates.io.
