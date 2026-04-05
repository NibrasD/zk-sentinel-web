use sentinel_core::{Severity, VulnKind, Vulnerability, ZkCircuit};

pub fn analyze(circuit: &ZkCircuit) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    for (i, _assert) in circuit.asserts.iter().enumerate() {
        findings.push(Vulnerability {
            kind: VulnKind::AssertNotConstraint,
            location: format!("assert {}", i),
            severity: Severity::High,
            description: "assert() does not generate a constraint — use === instead".to_string(),
            poc_witness: None,
        });
    }
    
    findings
}
