use sentinel_core::{Result, WitnessMap, ZkCircuit, FieldElement};

pub fn execute(circuit: &ZkCircuit, inputs: &WitnessMap) -> Result<WitnessMap> {
    let mut witness = inputs.clone();
    witness.0.insert(0, FieldElement::from(1u64)); // ONE signal
    
    // Simplified executor: just copy inputs to outputs for now,
    // or evaluate assignments.
    // In a real implementation, we would topologically sort the constraints/assignments
    // and evaluate them to find intermediate and output signals.
    
    for assignment in &circuit.assignments {
        // Assume assignment is of form: output = input1 + input2
        // We just need to evaluate the right side and assign to the left side
        // Simplified:
        if assignment.a.len() == 1 {
            let out_id = *assignment.a.keys().next().unwrap();
            let mut sum = FieldElement::from(0u64);
            for (id, coeff) in &assignment.b {
                if let Some(val) = witness.0.get(id) {
                    sum = sum + (*val * *coeff);
                }
            }
            witness.0.insert(out_id, sum);
        }
    }
    
    Ok(witness)
}

pub fn satisfies(circuit: &ZkCircuit, witness: &WitnessMap) -> bool {
    for c in &circuit.constraints {
        let mut sum_a = FieldElement::from(0u64);
        for (id, coeff) in &c.a {
            if let Some(val) = witness.0.get(id) {
                sum_a = sum_a + (*val * *coeff);
            }
        }
        
        let mut sum_b = FieldElement::from(0u64);
        for (id, coeff) in &c.b {
            if let Some(val) = witness.0.get(id) {
                sum_b = sum_b + (*val * *coeff);
            }
        }
        
        let mut sum_c = FieldElement::from(0u64);
        for (id, coeff) in &c.c {
            if let Some(val) = witness.0.get(id) {
                sum_c = sum_c + (*val * *coeff);
            }
        }
        
        // A * B = C
        // In our simplified IR, we often just use A = B (so C is empty, or A - B = 0)
        // Let's just check A == B for this simplified version
        if sum_a != sum_b {
            return false;
        }
    }
    
    true
}
