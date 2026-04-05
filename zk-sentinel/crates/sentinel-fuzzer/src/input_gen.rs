use sentinel_core::{FieldElement, WitnessMap, ZkCircuit};
use std::collections::HashMap;

// A simple pseudo-random number generator for deterministic fuzzing
struct Prng {
    state: u64,
}

impl Prng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state
    }
}

fn skewed_random(prng: &mut Prng) -> FieldElement {
    let r = prng.next_u64() % 100;
    if r < 70 {
        // 70% chance of special values
        let special = prng.next_u64() % 4;
        match special {
            0 => FieldElement::from(0u64),
            1 => FieldElement::from(1u64),
            2 => -FieldElement::from(1u64), // p-1
            _ => -FieldElement::from(2u64), // p-2
        }
    } else {
        // 30% uniform random (simplified to u64 for now)
        FieldElement::from(prng.next_u64())
    }
}

pub fn gen_inputs(circuit: &ZkCircuit, seed: u64) -> WitnessMap {
    let mut prng = Prng::new(seed);
    let mut map = HashMap::new();
    
    for &input_id in &circuit.public_inputs {
        map.insert(input_id, skewed_random(&mut prng));
    }
    
    WitnessMap(map)
}
