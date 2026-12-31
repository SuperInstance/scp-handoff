//! Names taken from Succession & Continuity Protocol v1.0 DRAFT.
//! No field in this module is invented beyond those names.

/// SCP document version string.
pub const SCP_VERSION: &str = "1.0";

/// SCP document status string.
pub const SCP_STATUS: &str = "DRAFT";

/// Exact artifact filenames from SCP §3.
pub const ARTIFACT_HANDOFF: &str = "handoff.md";
pub const ARTIFACT_CONTRACT: &str = "contract.json";
pub const ARTIFACT_TRACE: &str = "trace_log.txt";
pub const ARTIFACT_SNAPSHOT: &str = "context_snapshot";

pub const ARTIFACTS: [&str; 4] = [
    ARTIFACT_HANDOFF,
    ARTIFACT_CONTRACT,
    ARTIFACT_TRACE,
    ARTIFACT_SNAPSHOT,
];

/// Four Pillars, SCP §2, using the document titles without the section numbers.
pub const PILLAR_ARCHITECTURAL: &str = "Architectural Handover Notes";
pub const PILLAR_INTERFACE: &str = "Interface Contracts";
pub const PILLAR_FAILURE: &str = "Failure Modes & Edge Cases";
pub const PILLAR_KNOWLEDGE: &str = "Knowledge Traces";

pub const PILLARS: [&str; 4] = [
    PILLAR_ARCHITECTURAL,
    PILLAR_INTERFACE,
    PILLAR_FAILURE,
    PILLAR_KNOWLEDGE,
];

/// Required subsections of each pillar, in document order.
pub const SECTIONS_ARCHITECTURAL: [&str; 4] = [
    "Intent Documentation",
    "Design Constraints",
    "Dependency Map",
    "Logic Rationale",
];

pub const SECTIONS_INTERFACE: [&str; 4] = [
    "Input/Output Schema",
    "State Expectations",
    "Side-Effect Registry",
    "Protocol Versioning",
];

pub const SECTIONS_FAILURE: [&str; 4] = [
    "Error Signatures",
    "Known Weak Points",
    "Recovery Procedures",
    "Edge Case Catalog",
];

pub const SECTIONS_KNOWLEDGE: [&str; 4] = [
    "Provenance Links",
    "Mental Model Mapping",
    "Unresolved Questions",
    "Search Heuristics",
];

pub fn sections_for(pillar: &str) -> Option<&'static [&'static str; 4]> {
    match pillar {
        PILLAR_ARCHITECTURAL => Some(&SECTIONS_ARCHITECTURAL),
        PILLAR_INTERFACE => Some(&SECTIONS_INTERFACE),
        PILLAR_FAILURE => Some(&SECTIONS_FAILURE),
        PILLAR_KNOWLEDGE => Some(&SECTIONS_KNOWLEDGE),
        _ => None,
    }
}

/// Workflow names from SCP §4.
pub const ACTIVE_THREADS: &str = "Active Threads";
pub const OPEN_LOOPS: &str = "Open Loops";
pub const PRE_HANDOVER_AUDIT: &str = "Pre-Handover Audit";
pub const ACQUISITION_COMPLETE: &str = "Context Acquisition Complete";

/// Digest line written into handoff.md. Algorithm and placement are [design]:
/// SCP v1.0 does not define digest binding.
pub const DIGEST_PREFIX: &str = "contract.json sha256: ";

/// Closed refusal vocabulary. Each refusal names the missing pillar, section,
/// or artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalCode {
    MissingArtifact,
    MissingPillar,
    MissingSection,
    EmptySection,
    DigestMismatch,
    DigestAbsent,
    HandoffIncoherent,
    ContractInvalid,
    InputInvalid,
    AuditIncomplete,
    TraceEmpty,
    SnapshotEmpty,
    AcquisitionIncomplete,
}

impl RefusalCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MissingArtifact => "MISSING_ARTIFACT",
            Self::MissingPillar => "MISSING_PILLAR",
            Self::MissingSection => "MISSING_SECTION",
            Self::EmptySection => "EMPTY_SECTION",
            Self::DigestMismatch => "DIGEST_MISMATCH",
            Self::DigestAbsent => "DIGEST_ABSENT",
            Self::HandoffIncoherent => "HANDOFF_INCOHERENT",
            Self::ContractInvalid => "CONTRACT_INVALID",
            Self::InputInvalid => "INPUT_INVALID",
            Self::AuditIncomplete => "AUDIT_INCOMPLETE",
            Self::TraceEmpty => "TRACE_EMPTY",
            Self::SnapshotEmpty => "SNAPSHOT_EMPTY",
            Self::AcquisitionIncomplete => "ACQUISITION_INCOMPLETE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: RefusalCode,
    pub name: String,
}

impl Refusal {
    pub fn new(code: RefusalCode, name: impl Into<String>) -> Self {
        Self {
            code,
            name: name.into(),
        }
    }

    pub fn token(&self) -> String {
        format!("{}:{}", self.code.as_str(), self.name)
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token())
    }
}
