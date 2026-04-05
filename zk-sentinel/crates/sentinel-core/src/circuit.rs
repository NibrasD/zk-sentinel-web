//! Circuit representation.

use crate::field::FieldElement;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A unique identifier for a signal.
pub type SignalId = u64;

/// The kind of a signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignalKind {
    /// An input signal.
    Input,
    /// An output signal.
    Output,
    /// An intermediate signal.
    Intermediate,
}

/// A signal in the circuit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Signal {
    /// The name of the signal.
    pub name: String,
    /// The kind of the signal.
    pub kind: SignalKind,
}

/// A linear combination of signals.
pub type LinearCombination = HashMap<SignalId, FieldElement>;

/// A rank-1 constraint: A * B = C.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Constraint {
    /// The A linear combination.
    pub a: LinearCombination,
    /// The B linear combination.
    pub b: LinearCombination,
    /// The C linear combination.
    pub c: LinearCombination,
}

/// A zero-knowledge circuit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ZkCircuit {
    /// The signals in the circuit.
    pub signals: HashMap<SignalId, Signal>,
    /// The constraints in the circuit.
    pub constraints: Vec<Constraint>,
    /// The assignments in the circuit (e.g. <==, <--)
    pub assignments: Vec<Constraint>,
    /// The assertions in the circuit (e.g. assert())
    pub asserts: Vec<Constraint>,
    /// The public inputs to the circuit.
    pub public_inputs: Vec<SignalId>,
}

/// A mapping of signals to their values.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WitnessMap(pub HashMap<SignalId, FieldElement>);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circuit_creation() {
        let circuit = ZkCircuit {
            signals: HashMap::new(),
            constraints: vec![],
            assignments: vec![],
            asserts: vec![],
            public_inputs: vec![],
        };
        assert_eq!(circuit.constraints.len(), 0);
    }
}
