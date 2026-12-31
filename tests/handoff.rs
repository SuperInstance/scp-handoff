//! Pre-registered kills for scp-handoff 0.1.0.
//! Kill text lives in PRE-REGISTRATION.md and is not retuned here.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use scp_handoff::{
    acquire, audit_json, emit_contract, generate_from_json, parse_input, sha256_hex, validate_dir,
    ACQUISITION_COMPLETE, ARTIFACT_CONTRACT, ARTIFACT_HANDOFF, DIGEST_PREFIX, PILLARS,
    PILLAR_ARCHITECTURAL, PILLAR_FAILURE, PILLAR_INTERFACE, PILLAR_KNOWLEDGE,
};

fn scratch_root() -> PathBuf {
    match std::env::var_os("TMPDIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => std::env::temp_dir(),
    }
}

fn scratch(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = scratch_root().join(format!("scp-handoff-{label}-{nanos}"));
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn conforming_dir(label: &str) -> PathBuf {
    let dir = scratch(label);
    generate_from_json(scp_handoff::conforming_fixture_json(), &dir).expect("conforming generate");
    dir
}

fn reseal(dir: &Path) {
    let contract = fs::read(dir.join(ARTIFACT_CONTRACT)).expect("contract");
    let digest = sha256_hex(&contract);
    let handoff_path = dir.join(ARTIFACT_HANDOFF);
    let handoff = fs::read_to_string(&handoff_path).expect("handoff");
    let mut rewritten = String::new();
    let mut replaced = false;
    for line in handoff.lines() {
        if line.starts_with(DIGEST_PREFIX) {
            rewritten.push_str(DIGEST_PREFIX);
            rewritten.push_str(&digest);
            replaced = true;
        } else {
            rewritten.push_str(line);
        }
        rewritten.push('\n');
    }
    assert!(replaced, "digest line present before reseal");
    fs::write(handoff_path, rewritten).expect("rewrite handoff");
}

fn omit_pillar(dir: &Path, pillar: &str) {
    let input = parse_input(scp_handoff::conforming_fixture_json()).expect("fixture parses");
    let mut trimmed = input.clone();
    trimmed.pillars.retain(|item| item.name != pillar);
    let contract = emit_contract(&trimmed);
    fs::write(dir.join(ARTIFACT_CONTRACT), contract).expect("rewrite contract");

    let handoff_path = dir.join(ARTIFACT_HANDOFF);
    let handoff = fs::read_to_string(&handoff_path).expect("handoff");
    let stripped = strip_pillar_block(&handoff, pillar);
    fs::write(&handoff_path, stripped).expect("rewrite handoff");
    reseal(dir);
}

fn strip_pillar_block(handoff: &str, pillar: &str) -> String {
    let header = format!("## {pillar}");
    let mut out = String::new();
    let mut skipping = false;
    for line in handoff.lines() {
        if line.trim() == header {
            skipping = true;
            continue;
        }
        if skipping && line.starts_with("## ") {
            skipping = false;
        }
        if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[test]
fn k_pass_conforming_handoff_is_accepted() {
    let dir = conforming_dir("pass");
    let report = validate_dir(&dir);
    assert!(
        report.accepted(),
        "expected ACCEPT, refusals: {:?}",
        report.tokens()
    );
    let acquisition = acquire(&dir);
    assert!(acquisition.complete());
    assert_eq!(acquisition.phrase(), Some(ACQUISITION_COMPLETE));
    for artifact in scp_handoff::ARTIFACTS {
        assert!(dir.join(artifact).is_file(), "missing {artifact}");
    }
}

#[test]
fn k_p1_architectural_handover_notes_omitted_is_refused() {
    let dir = conforming_dir("p1");
    omit_pillar(&dir, PILLAR_ARCHITECTURAL);
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report.names_pillar(PILLAR_ARCHITECTURAL),
        "refusals: {:?}",
        report.tokens()
    );
}

#[test]
fn k_p2_interface_contracts_omitted_is_refused() {
    let dir = conforming_dir("p2");
    omit_pillar(&dir, PILLAR_INTERFACE);
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report.names_pillar(PILLAR_INTERFACE),
        "refusals: {:?}",
        report.tokens()
    );
}

#[test]
fn k_p3_failure_modes_omitted_is_refused() {
    let dir = conforming_dir("p3");
    omit_pillar(&dir, PILLAR_FAILURE);
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report.names_pillar(PILLAR_FAILURE),
        "refusals: {:?}",
        report.tokens()
    );
}

#[test]
fn k_p4_knowledge_traces_omitted_is_refused() {
    let dir = conforming_dir("p4");
    omit_pillar(&dir, PILLAR_KNOWLEDGE);
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report.names_pillar(PILLAR_KNOWLEDGE),
        "refusals: {:?}",
        report.tokens()
    );
}

#[test]
fn k_tamper_contract_json_is_refused() {
    let dir = conforming_dir("tamper");
    let path = dir.join(ARTIFACT_CONTRACT);
    let mut bytes = fs::read(&path).expect("contract");
    let last = bytes.len() - 2;
    bytes[last] ^= 0x01;
    fs::write(&path, bytes).expect("tamper");
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report
            .tokens()
            .iter()
            .any(|token| token == "DIGEST_MISMATCH:contract.json"),
        "refusals: {:?}",
        report.tokens()
    );
    let acquisition = acquire(&dir);
    assert!(!acquisition.complete());
    assert_eq!(acquisition.phrase(), None);
}

#[test]
fn k_loop_seeded_open_loop_fires_audit() {
    let report = audit_json(scp_handoff::open_loops_fixture_json()).expect("audit parses");
    assert!(report.fired, "seeded Open Loop must fire the audit");
    assert_eq!(report.open_loops.len(), 1);
    assert_eq!(report.open_loops[0], "rate-limit retry policy unverified");
    let summary = report.summary();
    assert!(summary.contains("audit: FIRED"));
    assert!(summary.contains("rate-limit retry policy unverified"));

    let clear = audit_json(scp_handoff::conforming_fixture_json()).expect("clear audit");
    assert!(!clear.fired);
    assert!(clear.open_loops.is_empty());
}

#[test]
fn k_art_missing_handoff_is_refused() {
    let dir = conforming_dir("art");
    let moved = dir.join("handoff.md.held");
    fs::rename(dir.join(ARTIFACT_HANDOFF), &moved).expect("hold handoff aside");
    let report = validate_dir(&dir);
    assert!(!report.accepted());
    assert!(
        report
            .tokens()
            .iter()
            .any(|token| token == "MISSING_ARTIFACT:handoff.md"),
        "refusals: {:?}",
        report.tokens()
    );
}

#[test]
fn sha256_abc_matches_fips_vector() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn pillar_table_matches_scp_order() {
    assert_eq!(
        PILLARS,
        [
            PILLAR_ARCHITECTURAL,
            PILLAR_INTERFACE,
            PILLAR_FAILURE,
            PILLAR_KNOWLEDGE
        ]
    );
}
