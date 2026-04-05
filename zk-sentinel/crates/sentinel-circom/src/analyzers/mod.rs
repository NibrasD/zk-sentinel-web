pub mod underconstrained;
pub mod overconstrained;
pub mod field_overflow;
pub mod assert_vs_constraint;

use sentinel_core::{ZkCircuit, Vulnerability};

pub fn run_all(circuit: &ZkCircuit) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    findings.extend(underconstrained::analyze(circuit));
    findings.extend(overconstrained::analyze(circuit));
    findings.extend(field_overflow::analyze(circuit));
    findings.extend(assert_vs_constraint::analyze(circuit));
    
    // Deduplicate by location and kind
    let mut unique_findings = Vec::new();
    let mut seen = std::collections::HashSet::new();
    
    for finding in findings {
        let key = format!("{:?}:{}", finding.kind, finding.location);
        if seen.insert(key) {
            unique_findings.push(finding);
        }
    }
    
    unique_findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::{Constraint, LinearCombination, Signal, SignalKind, FieldElement};
    use std::collections::HashMap;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_underconstrained_n_minus_1(n in 2..10u64) {
            let mut signals = HashMap::new();
            let mut constraints = Vec::new();
            
            for i in 1..=n {
                signals.insert(i, Signal {
                    name: format!("out{}", i),
                    kind: SignalKind::Output,
                });
            }
            
            // N-1 constraints
            for i in 1..n {
                let mut a = LinearCombination::new();
                a.insert(i, FieldElement::from(1u64));
                constraints.push(Constraint {
                    a,
                    b: LinearCombination::new(),
                    c: LinearCombination::new(),
                });
            }
            
            let circuit = ZkCircuit {
                signals,
                constraints,
                assignments: vec![],
                asserts: vec![],
                public_inputs: vec![],
            };
            
            let findings = underconstrained::analyze(&circuit);
            assert!(findings.len() >= 1);
        }

        #[test]
        fn test_fully_constrained(n in 1..10u64) {
            let mut signals = HashMap::new();
            let mut constraints = Vec::new();
            
            for i in 1..=n {
                signals.insert(i, Signal {
                    name: format!("out{}", i),
                    kind: SignalKind::Output,
                });
                
                let mut a = LinearCombination::new();
                a.insert(i, FieldElement::from(1u64));
                constraints.push(Constraint {
                    a,
                    b: LinearCombination::new(),
                    c: LinearCombination::new(),
                });
            }
            
            let circuit = ZkCircuit {
                signals,
                constraints,
                assignments: vec![],
                asserts: vec![],
                public_inputs: vec![],
            };
            
            let findings = underconstrained::analyze(&circuit);
            assert_eq!(findings.len(), 0);
        }
    }
}
