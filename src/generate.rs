//! Artifact generation. Compiles the Four Pillars into the four SCP §3 formats.

use std::fs;
use std::path::{Path, PathBuf};

use crate::audit::{audit_input, AuditReport};
use crate::input::{parse_input, HandoverInput};
use crate::json::quote;
use crate::sha256::sha256_hex;
use crate::spec::{
    Refusal, RefusalCode, ACTIVE_THREADS, ARTIFACT_CONTRACT, ARTIFACT_HANDOFF, ARTIFACT_SNAPSHOT,
    ARTIFACT_TRACE, DIGEST_PREFIX, OPEN_LOOPS, PRE_HANDOVER_AUDIT, SCP_STATUS, SCP_VERSION,
};

use crate::validate::validate_dir;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateOk {
    pub out_dir: PathBuf,
    pub audit: AuditReport,
    pub contract_sha256: String,
}

/// Parse structured JSON and write the four artifacts into `out_dir`.
pub fn generate_from_json(text: &str, out_dir: &Path) -> Result<GenerateOk, Vec<Refusal>> {
    let input = parse_input(text)?;
    generate_to_dir(&input, out_dir)
}

/// Write the four artifacts, then self-check the written package.
pub fn generate_to_dir(input: &HandoverInput, out_dir: &Path) -> Result<GenerateOk, Vec<Refusal>> {
    fs::create_dir_all(out_dir).map_err(|err| {
        vec![Refusal::new(
            RefusalCode::InputInvalid,
            format!("cannot create output directory ({err})"),
        )]
    })?;

    let audit = audit_input(input);
    let contract = emit_contract(input);
    let contract_path = out_dir.join(ARTIFACT_CONTRACT);
    fs::write(&contract_path, contract.as_bytes()).map_err(|err| {
        vec![Refusal::new(
            RefusalCode::MissingArtifact,
            format!("{ARTIFACT_CONTRACT} ({err})"),
        )]
    })?;
    let digest = sha256_hex(contract.as_bytes());

    let handoff = emit_handoff(input, &audit, &digest);
    write_artifact(out_dir, ARTIFACT_HANDOFF, handoff.as_bytes())?;
    write_artifact(
        out_dir,
        ARTIFACT_TRACE,
        emit_trace(input, &audit).as_bytes(),
    )?;
    write_artifact(
        out_dir,
        ARTIFACT_SNAPSHOT,
        input.context_snapshot.as_bytes(),
    )?;

    let report = validate_dir(out_dir);
    if !report.accepted() {
        return Err(report.refusals);
    }

    Ok(GenerateOk {
        out_dir: out_dir.to_path_buf(),
        audit,
        contract_sha256: digest,
    })
}

fn write_artifact(out_dir: &Path, name: &str, bytes: &[u8]) -> Result<(), Vec<Refusal>> {
    fs::write(out_dir.join(name), bytes).map_err(|err| {
        vec![Refusal::new(
            RefusalCode::MissingArtifact,
            format!("{name} ({err})"),
        )]
    })
}

/// Deterministic contract.json bytes. Key names are the SCP pillar and section titles.
pub fn emit_contract(input: &HandoverInput) -> String {
    let mut out = String::from("{\n");
    for (pillar_index, pillar) in input.pillars.iter().enumerate() {
        out.push_str("  ");
        out.push_str(&quote(pillar.name));
        out.push_str(": {\n");
        for (section_index, (section, body)) in pillar.sections.iter().enumerate() {
            out.push_str("    ");
            out.push_str(&quote(section));
            out.push_str(": ");
            out.push_str(&quote(body));
            if section_index + 1 != pillar.sections.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("  }");
        if pillar_index + 1 != input.pillars.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("}\n");
    out
}

fn emit_handoff(input: &HandoverInput, audit: &AuditReport, digest: &str) -> String {
    let mut out = String::new();
    out.push_str("# Succession & Continuity Protocol handover\n\n");
    out.push_str("Version: ");
    out.push_str(SCP_VERSION);
    out.push('\n');
    out.push_str("Status: ");
    out.push_str(SCP_STATUS);
    out.push_str("\n\n");

    out.push_str("## ");
    out.push_str(PRE_HANDOVER_AUDIT);
    out.push_str("\n\n");
    out.push_str("### ");
    out.push_str(ACTIVE_THREADS);
    out.push('\n');
    write_list(&mut out, &audit.active_threads);
    out.push('\n');
    out.push_str("### ");
    out.push_str(OPEN_LOOPS);
    out.push('\n');
    write_list(&mut out, &audit.open_loops);
    out.push('\n');

    for pillar in &input.pillars {
        out.push_str("## ");
        out.push_str(pillar.name);
        out.push_str("\n\n");
        for (section, body) in &pillar.sections {
            out.push_str("### ");
            out.push_str(section);
            out.push('\n');
            out.push_str(body.trim());
            out.push_str("\n\n");
        }
    }

    out.push_str("## Digest binding\n\n");
    out.push_str(DIGEST_PREFIX);
    out.push_str(digest);
    out.push('\n');
    out
}

fn write_list(out: &mut String, items: &[String]) {
    if items.is_empty() {
        out.push_str("(none listed)\n");
        return;
    }
    for item in items {
        out.push_str("- ");
        out.push_str(item);
        out.push('\n');
    }
}

fn emit_trace(input: &HandoverInput, audit: &AuditReport) -> String {
    let mut out = String::new();
    out.push_str(input.trace_log.trim());
    out.push_str("\n\n");
    out.push_str(&audit.summary());
    out
}
