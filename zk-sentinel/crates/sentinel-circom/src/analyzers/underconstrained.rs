use sentinel_core::{Severity, SignalKind, VulnKind, Vulnerability, ZkCircuit};
use std::collections::HashSet;

pub fn analyze(circuit: &ZkCircuit) -> Vec<Vulnerability> {
    let mut findings = Vec::new();
    
    let mut constrained_signals = HashSet::new();
    for constraint in &circuit.constraints {
        for id in constraint.a.keys() { constrained_signals.insert(*id); }
        for id in constraint.b.keys() { constrained_signals.insert(*id); }
        for id in constraint.c.keys() { constrained_signals.insert(*id); }
    }
    
    let mut assigned_signals = HashSet::new();
    for assignment in &circuit.assignments {
        for id in assignment.a.keys() { assigned_signals.insert(*id); }
        for id in assignment.b.keys() { assigned_signals.insert(*id); }
        for id in assignment.c.keys() { assigned_signals.insert(*id); }
    }
    
    for (id, signal) in &circuit.signals {
        if signal.kind == SignalKind::Output {
            if !constrained_signals.contains(id) {
                findings.push(Vulnerability {
                    kind: VulnKind::UnderConstrained,
                    location: format!("signal '{}'", signal.name),
                    severity: Severity::Critical,
                    description: format!("Output signal '{}' is never constrained", signal.name),
                    poc_witness: None,
                });
            }
        } else if assigned_signals.contains(id) && !constrained_signals.contains(id) {
            findings.push(Vulnerability {
                kind: VulnKind::UnderConstrained,
                location: format!("signal '{}'", signal.name),
                severity: Severity::High,
                description: format!("Signal '{}' is assigned but never constrained", signal.name),
                poc_witness: None,
            });
        }
    }
    
    findings
}
