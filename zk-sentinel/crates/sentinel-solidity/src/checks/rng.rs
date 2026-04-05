use sentinel_core::{Severity, VulnKind, Vulnerability};

pub fn check_weak_randomness(sol_source: &str) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    if sol_source.contains("block.timestamp") {
        findings.push(Vulnerability {
            kind: VulnKind::WeakPublicInput,
            location: "block.timestamp".to_string(),
            severity: Severity::Medium,
            description: "block.timestamp used as randomness source is manipulable by miners".to_string(),
            poc_witness: None,
        });
    }
    
    if sol_source.contains("blockhash") {
        findings.push(Vulnerability {
            kind: VulnKind::WeakPublicInput,
            location: "blockhash".to_string(),
            severity: Severity::Medium,
            description: "blockhash used alone is manipulable by miners".to_string(),
            poc_witness: None,
        });
    }
    
    findings
}
