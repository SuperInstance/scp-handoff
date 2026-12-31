#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod audit;
mod generate;
mod input;
mod json;
mod sha256;
mod spec;
mod validate;

pub use audit::{audit_input, audit_json, AuditReport};
pub use generate::{emit_contract, generate_from_json, generate_to_dir, GenerateOk};
pub use input::{parse_input, HandoverInput, PillarInput};
pub use sha256::{sha256, sha256_hex};
pub use spec::{
    sections_for, Refusal, RefusalCode, ACQUISITION_COMPLETE, ACTIVE_THREADS, ARTIFACTS,
    ARTIFACT_CONTRACT, ARTIFACT_HANDOFF, ARTIFACT_SNAPSHOT, ARTIFACT_TRACE, DIGEST_PREFIX,
    OPEN_LOOPS, PILLARS, PILLAR_ARCHITECTURAL, PILLAR_FAILURE, PILLAR_INTERFACE, PILLAR_KNOWLEDGE,
    PRE_HANDOVER_AUDIT, SCP_STATUS, SCP_VERSION,
};
pub use validate::{acquire, validate_dir, Acquisition, ValidationReport};

/// Conforming example input. Keys are the SCP document names.
pub fn conforming_fixture_json() -> &'static str {
    include_str!("../fixtures/conforming.json")
}

/// Same pillar record as [`conforming_fixture_json`], with one seeded Open Loop.
pub fn open_loops_fixture_json() -> &'static str {
    include_str!("../fixtures/open_loops.json")
}
