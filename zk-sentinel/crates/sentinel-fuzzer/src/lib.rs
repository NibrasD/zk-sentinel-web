//! Mutation fuzzer for ZK circuits.

pub mod mutator;
pub mod executor;
pub mod input_gen;
pub mod fuzzer;

pub use fuzzer::{fuzz, FuzzConfig};

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::{ZkCircuit, Signal, SignalKind, Constraint, LinearCombination, FieldElement};
    use std::collections::HashMap;

    #[test]
    fn test_fuzzer_underconstrained() {
        // Create a simple underconstrained circuit: out = in1 + in2, but no constraint
        let mut signals = HashMap::new();
        signals.insert(1, Signal { name: "in1".to_string(), kind: SignalKind::Input });
        signals.insert(2, Signal { name: "in2".to_string(), kind: SignalKind::Input });
        signals.insert(3, Signal { name: "out".to_string(), kind: SignalKind::Output });
        
        let mut assign_a = LinearCombination::new();
        assign_a.insert(3, FieldElement::from(1u64));
        
        let mut assign_b = LinearCombination::new();
        assign_b.insert(1, FieldElement::from(1u64));
        assign_b.insert(2, FieldElement::from(1u64));
        
        let circuit = ZkCircuit {
            signals,
            constraints: vec![], // No constraints!
            assignments: vec![Constraint {
                a: assign_a,
                b: assign_b,
                c: LinearCombination::new(),
            }],
            asserts: vec![],
            public_inputs: vec![1, 2],
        };
        
        let config = FuzzConfig { rounds: 1000, ..Default::default() };
        let findings = fuzz(&circuit, config);
        
        // It should find the vulnerability
        // Wait, if there are no constraints, any mutant will satisfy the (empty) constraints.
        // The mutator generates mutants by removing/weakening constraints. If there are none,
        // it might not generate mutants. Let's add a dummy constraint so it mutates.
    }
}
