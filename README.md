# scp-handoff

A handover between agents is easy to fake with a status dump. The next
agent then spends the first hour rediscovering why the last one made the
choices it made. The Succession & Continuity Protocol (SCP) v1.0 draft
asks for a different package: four named artifacts that carry the Four
Pillars, plus a pre-handover audit of Active Threads and Open Loops, plus
a successor check that says `Context Acquisition Complete` only after
those artifacts parse.

This crate generates that package from a JSON record and re-checks a
written package. It does not decide whether the prose is wise. It checks
that the names the protocol requires are present, that `contract.json`
still matches the digest recorded at generation, and that a missing
pillar or section is refused by name.

The protocol text is copied at
[`docs/source/Succession_Continuity_Protocol.md`](docs/source/Succession_Continuity_Protocol.md).
SCP v1.0 is marked DRAFT. Where that draft names a requirement and does
not define a schema, this crate records the gap as NOT-READY instead of
inventing a field.

## What the protocol requires

Four Pillars, each with the subsections named in the draft:

| Pillar | Sections |
| --- | --- |
| Architectural Handover Notes | Intent Documentation, Design Constraints, Dependency Map, Logic Rationale |
| Interface Contracts | Input/Output Schema, State Expectations, Side-Effect Registry, Protocol Versioning |
| Failure Modes & Edge Cases | Error Signatures, Known Weak Points, Recovery Procedures, Edge Case Catalog |
| Knowledge Traces | Provenance Links, Mental Model Mapping, Unresolved Questions, Search Heuristics |

Four artifacts:

| Artifact | Protocol format |
| --- | --- |
| `handoff.md` | Markdown, human-readable summaries |
| `contract.json` | JSON, machine-to-machine handover |
| `trace_log.txt` | Plain text, technical debugging context |
| `context_snapshot` | Serialized state |

Workflow steps the crate implements:

1. Pre-Handover Audit of Active Threads and Open Loops.
2. Artifact generation from the structured input.
3. Self-check of the written package, including `handoff.md`.
4. Write into a caller-supplied directory. The draft does not name the
   designated workspace, so remote Commit & Signal stays NOT-READY.
5. Successor verification. The phrase `Context Acquisition Complete` is
   returned only when validation accepts.

## Use

```rust
use scp_handoff::{acquire, generate_from_json, validate_dir};

let root = std::env::var_os("TMPDIR")
    .map(std::path::PathBuf::from)
    .unwrap_or_else(std::env::temp_dir);
let dir = root.join("scp-handoff-doctest");
std::fs::create_dir_all(&dir).expect("scratch directory");
generate_from_json(scp_handoff::conforming_fixture_json(), &dir)
    .expect("the conforming fixture generates");
assert!(validate_dir(&dir).accepted());
assert_eq!(
    acquire(&dir).phrase(),
    Some("Context Acquisition Complete")
);
```

Command line, after `cargo build`:

```text
scp-handoff audit fixtures/conforming.json
scp-handoff generate fixtures/conforming.json "$TMPDIR/scp-handoff-out"
scp-handoff validate "$TMPDIR/scp-handoff-out"
scp-handoff acquire "$TMPDIR/scp-handoff-out"
```

A refusal prints a closed token, for example
`MISSING_PILLAR:Knowledge Traces` or `DIGEST_MISMATCH:contract.json`.

## What stayed outside the draft

These items are required to run a generator, and the draft does not
define them. They are `[design]` in this crate, not protocol law:

- JSON keys equal the draft's pillar and section titles.
- `contract.json` carries all Four Pillars so a machine successor can
  parse them. The draft does not assign pillars to artifacts.
- Digest binding is SHA-256 of the generated `contract.json` bytes,
  recorded in `handoff.md` as `contract.json sha256: …`.
- `context_snapshot` is stored as the opaque non-empty string supplied
  in the input. The draft says "Serialized State" and names no encoding.
- A listed Open Loop is treated as unresolved, so the audit fires.
- Handoff coherence means every required heading is present with a
  non-empty body.

Still NOT-READY, because filling them would mean guessing:

- A formal JSON Schema for `contract.json` (the draft says "JSON/Schema"
  and publishes none).
- The serialization format of `context_snapshot`.
- The designated workspace path and the signal format for Commit & Signal.
- Whether an unresolved Open Loop blocks the successor from proceeding.
- A semantic test that the successor "understands" the handover.

## Limits

A pass means the written package contains the named artifacts, pillars,
and sections, and that `contract.json` matches its recorded digest. It
does not mean the successor can resume the original task, and it does
not certify the truth of the notes.

This crate was unpublished at the 0.1.0 session. `publish = false` at that session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

License: MIT OR Apache-2.0.

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
