//! Pre-Handover Audit: identify Active Threads and Open Loops (SCP §4 step 1).
//!
//! SCP v1.0 names the audit and the two lists. It does not define a resolved
//! marker. This crate treats every listed Open Loop as unresolved, so a seeded
//! Open Loop fires the audit. That reading is [design].

use crate::input::HandoverInput;
use crate::spec::{Refusal, OPEN_LOOPS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditReport {
    pub active_threads: Vec<String>,
    pub open_loops: Vec<String>,
    pub fired: bool,
}

impl AuditReport {
    pub fn summary(&self) -> String {
        let mut out = String::new();
        out.push_str("Pre-Handover Audit\n");
        out.push_str(&format!(
            "Active Threads: {}/{}\n",
            self.active_threads.len(),
            self.active_threads.len()
        ));
        for thread in &self.active_threads {
            out.push_str("- ");
            out.push_str(thread);
            out.push('\n');
        }
        out.push_str(&format!(
            "Open Loops: {}/{}\n",
            self.open_loops.len(),
            self.open_loops.len()
        ));
        for loop_name in &self.open_loops {
            out.push_str("- ");
            out.push_str(loop_name);
            out.push('\n');
        }
        if self.fired {
            out.push_str("audit: FIRED\n");
            out.push_str(OPEN_LOOPS);
            out.push('\n');
            for loop_name in &self.open_loops {
                out.push_str("unresolved: ");
                out.push_str(loop_name);
                out.push('\n');
            }
        } else {
            out.push_str("audit: CLEAR\n");
        }
        out
    }
}

/// Identify Active Threads and Open Loops. Fires when any Open Loop is listed.
pub fn audit_input(input: &HandoverInput) -> AuditReport {
    AuditReport {
        active_threads: input.active_threads.clone(),
        open_loops: input.open_loops.clone(),
        fired: !input.open_loops.is_empty(),
    }
}

/// Parse JSON and run the audit. Missing Active Threads or Open Loops is
/// AUDIT_INCOMPLETE and names the missing list.
pub fn audit_json(text: &str) -> Result<AuditReport, Vec<Refusal>> {
    let input = crate::input::parse_input(text)?;
    Ok(audit_input(&input))
}
