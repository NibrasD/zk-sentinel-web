//! Circom parser and analyzer.

pub mod lexer;
pub mod ast;
pub mod parser;
pub mod lowering;
pub mod analyzers;

use sentinel_core::{Result, ZkCircuit};
use std::path::Path;
use std::fs;

pub fn parse_circom_file(path: &Path) -> Result<ZkCircuit> {
    let source = fs::read_to_string(path).map_err(sentinel_core::SentinelError::IoError)?;
    let tokens = lexer::tokenize(&source)?;
    let ast = parser::parse(tokens)?;
    lowering::lower_to_circuit(ast)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_parse_fixtures() {
        let fixtures = vec![
            "../../tests/fixtures/safe_adder.circom",
            "../../tests/fixtures/underconstrained_transfer.circom",
            "../../tests/fixtures/overconstrained_multiplier.circom",
        ];

        for fixture in fixtures {
            let path = PathBuf::from(fixture);
            let circuit = parse_circom_file(&path).unwrap();
            println!("Parsed {}: {} constraints", fixture, circuit.constraints.len());
        }
    }
}
