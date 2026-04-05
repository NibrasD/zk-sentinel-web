use sentinel_core::{Severity, VulnKind, Vulnerability, ZkCircuit};

pub fn analyze(circuit: &ZkCircuit) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    // Detect duplicate constraints
    for (i, c1) in circuit.constraints.iter().enumerate() {
        for (j, c2) in circuit.constraints.iter().enumerate() {
            if i < j && c1.a == c2.a && c1.b == c2.b && c1.c == c2.c {
                findings.push(Vulnerability {
                    kind: VulnKind::OverConstrained,
                    location: format!("constraint {}", i),
                    severity: Severity::High,
                    description: "Duplicate constraint detected".to_string(),
                    poc_witness: None,
                });
            }
        }
    }
    
    // Detect logically impossible constraints (a === b where a != b and both are literals)
    // In our simplified IR, literals are mapped to the ONE signal (id 0)
    for (i, c) in circuit.constraints.iter().enumerate() {
        if c.a.len() == 1 && c.b.len() == 1 && c.a.contains_key(&0) && c.b.contains_key(&0) {
            let a_val = c.a.get(&0).unwrap();
            let b_val = c.b.get(&0).unwrap();
            if a_val != b_val {
                findings.push(Vulnerability {
                    kind: VulnKind::OverConstrained,
                    location: format!("constraint {}", i),
                    severity: Severity::High,
                    description: format!("Logically impossible constraint: {} === {}", a_val, b_val),
                    poc_witness: None,
                });
            }
        }
    }
    
    findings
}
