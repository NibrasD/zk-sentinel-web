use crate::extractor::VerifierInfo;
use sentinel_core::{Severity, VulnKind, Vulnerability};

pub fn check_proof_replay(info: &VerifierInfo) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    for func in &info.functions {
        if func.takes_proof {
            if !func.checks_used && !func.writes_storage {
                findings.push(Vulnerability {
                    kind: VulnKind::ProofReplay,
                    location: format!("function {}", func.name),
                    severity: Severity::Critical,
                    description: "Proof replay vulnerability: function verifies proof but does not record it as used in storage".to_string(),
                    poc_witness: None,
                });
            } else if func.checks_used && !func.writes_storage {
                findings.push(Vulnerability {
                    kind: VulnKind::ProofReplay,
                    location: format!("function {}", func.name),
                    severity: Severity::High,
                    description: "TOCTOU race possible: checks if proof is used but does not write to storage".to_string(),
                    poc_witness: None,
                });
            }
        }
    }
    
    findings
}
