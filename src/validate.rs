//! Re-check a written handover package against the Four Pillars and the
//! digest binding. Successor verification confirms "Context Acquisition Complete"
//! only when that re-check accepts.

use std::fs;
use std::path::Path;

use crate::json::{self, Json};
use crate::sha256::sha256_hex;
use crate::spec::{
    sections_for, Refusal, RefusalCode, ACQUISITION_COMPLETE, ARTIFACTS, ARTIFACT_CONTRACT,
    ARTIFACT_HANDOFF, ARTIFACT_SNAPSHOT, ARTIFACT_TRACE, DIGEST_PREFIX, PILLARS,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    pub refusals: Vec<Refusal>,
}

impl ValidationReport {
    pub fn accepted(&self) -> bool {
        self.refusals.is_empty()
    }

    pub fn tokens(&self) -> Vec<String> {
        self.refusals.iter().map(Refusal::token).collect()
    }

    pub fn names_pillar(&self, pillar: &str) -> bool {
        self.refusals
            .iter()
            .any(|refusal| refusal.code == RefusalCode::MissingPillar && refusal.name == pillar)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acquisition {
    pub validation: ValidationReport,
    phrase: Option<&'static str>,
}

impl Acquisition {
    pub fn complete(&self) -> bool {
        self.phrase == Some(ACQUISITION_COMPLETE)
    }

    pub fn phrase(&self) -> Option<&'static str> {
        self.phrase
    }
}

/// Validate the four artifacts in `dir`.
pub fn validate_dir(dir: &Path) -> ValidationReport {
    let mut refusals = Vec::new();

    for artifact in ARTIFACTS {
        if !dir.join(artifact).is_file() {
            refusals.push(Refusal::new(RefusalCode::MissingArtifact, artifact));
        }
    }
    if refusals
        .iter()
        .any(|refusal| refusal.code == RefusalCode::MissingArtifact)
    {
        return ValidationReport { refusals };
    }

    let handoff = read_text(dir, ARTIFACT_HANDOFF, &mut refusals);
    let contract = read_bytes(dir, ARTIFACT_CONTRACT, &mut refusals);
    let trace = read_text(dir, ARTIFACT_TRACE, &mut refusals);
    let snapshot = read_bytes(dir, ARTIFACT_SNAPSHOT, &mut refusals);

    if let Some(trace) = trace.as_deref() {
        if trace.trim().is_empty() {
            refusals.push(Refusal::new(RefusalCode::TraceEmpty, ARTIFACT_TRACE));
        }
    }
    if let Some(snapshot) = snapshot.as_deref() {
        if snapshot.iter().all(u8::is_ascii_whitespace) {
            refusals.push(Refusal::new(RefusalCode::SnapshotEmpty, ARTIFACT_SNAPSHOT));
        }
    }

    if let Some(contract) = contract.as_deref() {
        check_contract(contract, &mut refusals);
        if let Some(handoff) = handoff.as_deref() {
            check_digest(handoff, contract, &mut refusals);
        }
    }
    if let Some(handoff) = handoff.as_deref() {
        check_handoff(handoff, &mut refusals);
    }

    ValidationReport { refusals }
}

/// Successor step: parse the artifacts and confirm acquisition only on accept.
pub fn acquire(dir: &Path) -> Acquisition {
    let validation = validate_dir(dir);
    if validation.accepted() {
        Acquisition {
            validation,
            phrase: Some(ACQUISITION_COMPLETE),
        }
    } else {
        let mut validation = validation;
        validation.refusals.push(Refusal::new(
            RefusalCode::AcquisitionIncomplete,
            ACQUISITION_COMPLETE,
        ));
        Acquisition {
            validation,
            phrase: None,
        }
    }
}

fn read_text(dir: &Path, name: &str, refusals: &mut Vec<Refusal>) -> Option<String> {
    match fs::read_to_string(dir.join(name)) {
        Ok(text) => Some(text),
        Err(err) => {
            refusals.push(Refusal::new(
                RefusalCode::MissingArtifact,
                format!("{name} ({err})"),
            ));
            None
        }
    }
}

fn read_bytes(dir: &Path, name: &str, refusals: &mut Vec<Refusal>) -> Option<Vec<u8>> {
    match fs::read(dir.join(name)) {
        Ok(bytes) => Some(bytes),
        Err(err) => {
            refusals.push(Refusal::new(
                RefusalCode::MissingArtifact,
                format!("{name} ({err})"),
            ));
            None
        }
    }
}

fn check_contract(bytes: &[u8], refusals: &mut Vec<Refusal>) {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            refusals.push(Refusal::new(
                RefusalCode::ContractInvalid,
                ARTIFACT_CONTRACT,
            ));
            return;
        }
    };
    let value = match json::parse(text) {
        Ok(value) => value,
        Err(err) => {
            refusals.push(Refusal::new(
                RefusalCode::ContractInvalid,
                format!("{ARTIFACT_CONTRACT} ({})", err.message),
            ));
            return;
        }
    };
    if value.as_object().is_none() {
        refusals.push(Refusal::new(
            RefusalCode::ContractInvalid,
            ARTIFACT_CONTRACT,
        ));
        return;
    }
    for pillar in PILLARS {
        check_contract_pillar(&value, pillar, refusals);
    }
}

fn check_contract_pillar(value: &Json, pillar: &str, refusals: &mut Vec<Refusal>) {
    let Some(node) = value.get(pillar) else {
        refusals.push(Refusal::new(RefusalCode::MissingPillar, pillar));
        return;
    };
    if node.as_object().is_none() {
        refusals.push(Refusal::new(RefusalCode::MissingPillar, pillar));
        return;
    }
    let Some(sections) = sections_for(pillar) else {
        return;
    };
    for section in sections {
        match node.get(section).and_then(Json::as_str) {
            None => refusals.push(Refusal::new(RefusalCode::MissingSection, *section)),
            Some(text) if text.trim().is_empty() => {
                refusals.push(Refusal::new(RefusalCode::EmptySection, *section));
            }
            Some(_) => {}
        }
    }
}

fn check_digest(handoff: &str, contract: &[u8], refusals: &mut Vec<Refusal>) {
    let recorded = handoff.lines().find_map(|line| {
        line.strip_prefix(DIGEST_PREFIX)
            .map(|hex| hex.trim().to_string())
    });
    let Some(recorded) = recorded else {
        refusals.push(Refusal::new(RefusalCode::DigestAbsent, ARTIFACT_CONTRACT));
        return;
    };
    let actual = sha256_hex(contract);
    if recorded != actual {
        refusals.push(Refusal::new(RefusalCode::DigestMismatch, ARTIFACT_CONTRACT));
    }
}

fn check_handoff(handoff: &str, refusals: &mut Vec<Refusal>) {
    if handoff.trim().is_empty() {
        refusals.push(Refusal::new(
            RefusalCode::HandoffIncoherent,
            ARTIFACT_HANDOFF,
        ));
        return;
    }
    for pillar in PILLARS {
        if !heading_present(handoff, pillar) {
            refusals.push(Refusal::new(RefusalCode::MissingPillar, pillar));
            continue;
        }
        let Some(sections) = sections_for(pillar) else {
            continue;
        };
        for section in sections {
            match section_body(handoff, section) {
                None => refusals.push(Refusal::new(RefusalCode::MissingSection, *section)),
                Some(body) if body.trim().is_empty() => {
                    refusals.push(Refusal::new(RefusalCode::EmptySection, *section));
                }
                Some(_) => {}
            }
        }
    }
}

fn heading_present(markdown: &str, title: &str) -> bool {
    markdown.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == format!("## {title}") || trimmed == format!("### {title}")
    })
}

fn section_body(markdown: &str, title: &str) -> Option<String> {
    let lines: Vec<&str> = markdown.lines().collect();
    let header = format!("### {title}");
    let start = lines.iter().position(|line| line.trim() == header)?;
    let mut body = String::new();
    for line in lines.iter().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") || trimmed.starts_with("### ") {
            break;
        }
        body.push_str(line);
        body.push('\n');
    }
    Some(body)
}
