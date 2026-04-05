use sentinel_core::{Severity, VulnKind, Vulnerability, ZkCircuit};

pub fn check_public_input_binding(sol_source: &str, circuit: &ZkCircuit) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    for input_id in &circuit.public_inputs {
        if let Some(signal) = circuit.signals.get(input_id) {
            let name = &signal.name;
            // Check if the solidity source mentions this public input
            // If it's a critical input like "recipient" or "amount", it should be validated
            if name.contains("recipient") || name.contains("amount") || name.contains("address") {
                if !sol_source.contains(&format!("msg.sender")) && !sol_source.contains("require(") {
                    findings.push(Vulnerability {
                        kind: VulnKind::WeakPublicInput,
                        location: format!("public input {}", name),
                        severity: Severity::High,
                        description: format!("Public input '{}' is not validated against msg.sender or expected state", name),
                        poc_witness: None,
                    });
                }
            }
        }
    }
    
    findings
}
