# RESULTS — scp-handoff 0.1.0

Measured 2026-12-31. PRE-REGISTRATION.md was frozen before the first
`cargo test`. Freeze record:

```
6864afebb5b41c90eb2c3134d13b1a12209037ecce470794807bbf0548031eef  PRE-REGISTRATION.md
frozen_utc 2026-12-31T23:30:54Z
```

`sha256sum -c` reported `PRE-REGISTRATION.md: OK` after the battery.
Kill text was not retuned.

Source copy `docs/source/Succession_Continuity_Protocol.md` SHA-256
`c5b0aa57a3a17a6c0324e377e7e97cca3e035df8600e40e4b57e7844280057ba`
matches `/mnt/c/Users/casey/Succession_Continuity_Protocol.md`.

## Gates

| Gate | Result |
| --- | --- |
| `cargo test` stable 1.99.1 | 11/11 passed (10 integration, 1 doctest, 0 lib unit) |
| `cargo test --all-targets` stable | 10/10 integration passed; doctest is outside `--all-targets` |
| `cargo test` 1.70.0 | 11/11 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

## Kill battery

Kills held: 8/8.

| ID | Observed |
| --- | --- |
| K-PASS | ACCEPT; acquire printed `Context Acquisition Complete` |
| K-P1 | REFUSE, `MISSING_PILLAR:Architectural Handover Notes` |
| K-P2 | REFUSE, `MISSING_PILLAR:Interface Contracts` |
| K-P3 | REFUSE, `MISSING_PILLAR:Failure Modes & Edge Cases` |
| K-P4 | REFUSE, `MISSING_PILLAR:Knowledge Traces` |
| K-TAMPER | REFUSE, `DIGEST_MISMATCH:contract.json`; acquire did not confirm |
| K-LOOP | audit FIRED; Open Loops 1/1; named `rate-limit retry policy unverified` |
| K-ART | REFUSE, `MISSING_ARTIFACT:handoff.md` |

Supporting checks 2/2: SHA-256(`abc`) matched the FIPS vector; pillar order matched the SCP table.

## CLI run

Scratch: `/home/proart/tmp/scp-handoff-results-run`.

Conforming generate wrote 4/4 artifacts: `handoff.md`, `contract.json`,
`trace_log.txt`, `context_snapshot`.

```
contract.json sha256: 45651d4114836ae9a36cbad40f95b9a28e9ac2ab3a76669c1965d1d6def4c6b2
```

`sha256sum` of the written `contract.json` matched that digest.
Validate printed `ACCEPT`. Acquire printed `Context Acquisition Complete`.

Conforming audit: Active Threads 2/2, Open Loops 0/0, `audit: CLEAR`.

Open-loop audit: Active Threads 2/2, Open Loops 1/1, `audit: FIRED`,
named `rate-limit retry policy unverified`. Generate still wrote the
package, because SCP v1.0 does not say an Open Loop blocks artifact
generation. Acquire of that package printed `Context Acquisition Complete`
after validation accepted the recorded loop. Whether an unresolved loop
should block the successor stays NOT-READY.

The two fixtures share one `contract.json` digest because both carry the
same Four Pillars. Their `handoff.md` digests differ:
`dcc15e74c5a64e4c24628aea359b11b32e235d34df0be36751582856a9a4f452`
(conforming) and
`28b187da1bc83d44f8ac539325cf8fa383180cf7c3294b9f28e8ade0079c87e2`
(open loop).

Tamper: one byte of `contract.json` flipped, recorded digest left
unchanged. Validate printed `REFUSE` and `DIGEST_MISMATCH:contract.json`.
The same flip also broke JSON, so `CONTRACT_INVALID` was printed beside
the digest refusal. Acquire did not print `Context Acquisition Complete`.

Clean omission of `Knowledge Traces` from both `handoff.md` and
`contract.json`, with the digest resealed: validate printed `REFUSE` and
`MISSING_PILLAR:Knowledge Traces` twice (once per artifact). Acquire did
not confirm.

## CI

First push `a59c2777f5541a7b3849764f62acaf3a59628e37`, run
https://github.com/SuperInstance/scp-handoff/actions/runs/53055953578
concluded **failure**. `cargo test --all-targets` on ubuntu-latest:
3/10 integration tests passed, 7/10 failed. Each failure was
`Permission denied` creating a scratch directory under the hardcoded
path `/home/proart/tmp`. The three tests that do not write a package
passed: K-LOOP, S-SHA, S-ORDER.

The scratch root was then taken from `TMPDIR`, falling back to the
process temp directory. Kill expected tokens were not changed.
PRE-REGISTRATION.md hash stayed
`6864afebb5b41c90eb2c3134d13b1a12209037ecce470794807bbf0548031eef`.
Local gates after that fix: stable 11/11, MSRV 1.70.0 11/11, clippy
clean, fmt clean.

Second push `d333e07271c1b05a182d643c136c30c199880fa6`, run
https://github.com/SuperInstance/scp-handoff/actions/runs/53056092316
concluded **success**. `cargo test --all-targets` reported the
integration battery 10/10. Steps Run tests, Run clippy, and Check
formatting all succeeded. The README doctest is outside `--all-targets`;
it passed 1/1 on the local stable and 1.70.0 runs.

## What this run does not show

A pass is a presence and digest check against the names in SCP v1.0
DRAFT. It is not evidence that a successor understood the handover.
JSON Schema, `context_snapshot` encoding, and the designated workspace
remain NOT-READY, as listed in README.md.
