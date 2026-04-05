use sentinel_core::ZkCircuit;

pub fn generate_mutants(circuit: &ZkCircuit, max: usize) -> Vec<ZkCircuit> {
    let mut mutants = Vec::new();
    
    // RemoveConstraint
    for i in 0..circuit.constraints.len() {
        if mutants.len() >= max { break; }
        let mut mutant = circuit.clone();
        mutant.constraints.remove(i);
        mutants.push(mutant);
    }
    
    // WeakenConstraint (replace a === b with a === 0)
    for i in 0..circuit.constraints.len() {
        if mutants.len() >= max { break; }
        let mut mutant = circuit.clone();
        mutant.constraints[i].b.clear();
        mutants.push(mutant);
    }
    
    // SwapSignals
    for i in 0..circuit.constraints.len() {
        if mutants.len() >= max { break; }
        let mut mutant = circuit.clone();
        let c = &mut mutant.constraints[i];
        
        let a_keys: Vec<_> = c.a.keys().cloned().collect();
        let b_keys: Vec<_> = c.b.keys().cloned().collect();
        
        if !a_keys.is_empty() && !b_keys.is_empty() {
            let a_k = a_keys[0];
            let b_k = b_keys[0];
            let a_v = c.a.remove(&a_k).unwrap();
            let b_v = c.b.remove(&b_k).unwrap();
            c.a.insert(b_k, b_v);
            c.b.insert(a_k, a_v);
            mutants.push(mutant);
        }
    }
    
    // NegateLinearComb
    for i in 0..circuit.constraints.len() {
        if mutants.len() >= max { break; }
        let mut mutant = circuit.clone();
        let c = &mut mutant.constraints[i];
        
        for val in c.a.values_mut() {
            *val = -*val;
        }
        mutants.push(mutant);
    }
    
    mutants
}
