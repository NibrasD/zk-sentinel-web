use crate::{executor, input_gen, mutator};
use sentinel_core::{Severity, VulnKind, Vulnerability, ZkCircuit, SignalKind};

pub struct FuzzConfig {
    pub rounds: usize,
    pub timeout_secs: u64,
    pub seed: Option<u64>,
}

impl Default for FuzzConfig {
    fn default() -> Self {
        Self {
            rounds: 10_000,
            timeout_secs: 60,
            seed: None,
        }
    }
}

pub fn fuzz(circuit: &ZkCircuit, config: FuzzConfig) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    let base_seed = config.seed.unwrap_or(42);
    
    // Find output signals to compare
    let output_signals: Vec<_> = circuit.signals.iter()
        .filter(|(_, s)| s.kind == SignalKind::Output)
        .map(|(id, _)| *id)
        .collect();
        
    for round in 0..config.rounds {
        let seed = base_seed + round as u64;
        let input = input_gen::gen_inputs(circuit, seed);
        
        let original_witness = match executor::execute(circuit, &input) {
            Ok(w) => w,
            Err(_) => continue,
        };
        
        let mutants = mutator::generate_mutants(circuit, 20);
        
        for mutant in mutants {
            let mutant_witness = match executor::execute(&mutant, &input) {
                Ok(w) => w,
                Err(_) => continue,
            };
            
            // Check if outputs differ
            let mut outputs_differ = false;
            for id in &output_signals {
                let orig_val = original_witness.0.get(id);
                let mut_val = mutant_witness.0.get(id);
                if orig_val != mut_val {
                    outputs_differ = true;
                    break;
                }
            }
            
            if outputs_differ {
                // TCCT violation: mutant gives different output but both satisfy original constraints
                if executor::satisfies(circuit, &mutant_witness) {
                    findings.push(Vulnerability {
                        kind: VulnKind::UnderConstrained,
                        location: "circuit".to_string(),
                        severity: Severity::Critical,
                        description: format!("Reproduced with seed {}", seed),
                        poc_witness: Some(mutant_witness),
                    });
                    return findings; // Return early on first finding
                }
            }
        }
    }
    
    findings
}
