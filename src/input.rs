//! Structured handover input. JSON keys are the SCP document names.

use crate::json::{self, Json};
use crate::spec::{
    sections_for, Refusal, RefusalCode, ACTIVE_THREADS, ARTIFACT_SNAPSHOT, ARTIFACT_TRACE,
    OPEN_LOOPS, PILLARS,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PillarInput {
    pub name: &'static str,
    pub sections: Vec<(&'static str, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandoverInput {
    pub pillars: Vec<PillarInput>,
    pub active_threads: Vec<String>,
    pub open_loops: Vec<String>,
    pub trace_log: String,
    pub context_snapshot: String,
}

pub fn parse_input(text: &str) -> Result<HandoverInput, Vec<Refusal>> {
    let value = json::parse(text).map_err(|err| {
        vec![Refusal::new(
            RefusalCode::InputInvalid,
            format!("JSON ({})", err.message),
        )]
    })?;
    from_json(&value)
}

pub fn from_json(value: &Json) -> Result<HandoverInput, Vec<Refusal>> {
    let mut refusals = Vec::new();
    if value.as_object().is_none() {
        return Err(vec![Refusal::new(
            RefusalCode::InputInvalid,
            "handover input must be a JSON object",
        )]);
    }

    let mut pillars = Vec::new();
    for pillar in PILLARS {
        match read_pillar(value, pillar) {
            Ok(parsed) => pillars.push(parsed),
            Err(mut found) => refusals.append(&mut found),
        }
    }

    let active_threads = match read_string_list(value, ACTIVE_THREADS) {
        Ok(list) => list,
        Err(refusal) => {
            refusals.push(refusal);
            Vec::new()
        }
    };
    let open_loops = match read_string_list(value, OPEN_LOOPS) {
        Ok(list) => list,
        Err(refusal) => {
            refusals.push(refusal);
            Vec::new()
        }
    };
    let trace_log = match read_required_string(value, ARTIFACT_TRACE) {
        Ok(text) => text,
        Err(refusal) => {
            refusals.push(refusal);
            String::new()
        }
    };
    let context_snapshot = match read_required_string(value, ARTIFACT_SNAPSHOT) {
        Ok(text) => text,
        Err(refusal) => {
            refusals.push(refusal);
            String::new()
        }
    };

    if refusals.is_empty() {
        Ok(HandoverInput {
            pillars,
            active_threads,
            open_loops,
            trace_log,
            context_snapshot,
        })
    } else {
        Err(refusals)
    }
}

fn read_pillar(value: &Json, pillar: &'static str) -> Result<PillarInput, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let Some(node) = value.get(pillar) else {
        return Err(vec![Refusal::new(RefusalCode::MissingPillar, pillar)]);
    };
    if node.as_object().is_none() {
        return Err(vec![Refusal::new(
            RefusalCode::InputInvalid,
            format!("{pillar} must be a JSON object"),
        )]);
    }
    let sections_spec = sections_for(pillar).expect("pillar names are closed");
    let mut sections = Vec::new();
    for section in sections_spec {
        match node.get(section) {
            None => refusals.push(Refusal::new(RefusalCode::MissingSection, *section)),
            Some(entry) => match entry.as_str() {
                None => refusals.push(Refusal::new(
                    RefusalCode::InputInvalid,
                    format!("{section} must be a string"),
                )),
                Some(text) if text.trim().is_empty() => {
                    refusals.push(Refusal::new(RefusalCode::EmptySection, *section));
                }
                Some(text) => sections.push((*section, text.to_string())),
            },
        }
    }
    if refusals.is_empty() {
        Ok(PillarInput {
            name: pillar,
            sections,
        })
    } else {
        Err(refusals)
    }
}

fn read_string_list(value: &Json, key: &'static str) -> Result<Vec<String>, Refusal> {
    let Some(node) = value.get(key) else {
        return Err(Refusal::new(RefusalCode::AuditIncomplete, key));
    };
    let Some(items) = node.as_array() else {
        return Err(Refusal::new(
            RefusalCode::InputInvalid,
            format!("{key} must be a JSON array of strings"),
        ));
    };
    let mut out = Vec::new();
    for item in items {
        match item.as_str() {
            Some(text) if !text.trim().is_empty() => out.push(text.to_string()),
            Some(_) => {
                return Err(Refusal::new(
                    RefusalCode::InputInvalid,
                    format!("{key} entries must be non-empty strings"),
                ))
            }
            None => {
                return Err(Refusal::new(
                    RefusalCode::InputInvalid,
                    format!("{key} entries must be strings"),
                ))
            }
        }
    }
    Ok(out)
}

fn read_required_string(value: &Json, key: &'static str) -> Result<String, Refusal> {
    match value.get(key).and_then(Json::as_str) {
        Some(text) if !text.trim().is_empty() => Ok(text.to_string()),
        Some(_) if key == ARTIFACT_TRACE => Err(Refusal::new(RefusalCode::TraceEmpty, key)),
        Some(_) => Err(Refusal::new(RefusalCode::SnapshotEmpty, key)),
        None => Err(Refusal::new(RefusalCode::MissingArtifact, key)),
    }
}
