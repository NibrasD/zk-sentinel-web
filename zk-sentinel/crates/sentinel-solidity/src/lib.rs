//! Solidity verifier analyzer.

pub mod extractor;
pub mod checks;

use sentinel_core::{Result, SentinelError, Vulnerability, ZkCircuit};
use std::path::Path;
use std::fs;

pub fn analyze_verifier(sol_path: &Path, circuit: Option<&ZkCircuit>) -> Result<Vec<Vulnerability>> {
    let source = fs::read_to_string(sol_path).map_err(SentinelError::IoError)?;
    let info = extractor::extract_verifier_info(&source);
    
    let mut findings = Vec::new();
    findings.extend(checks::replay::check_proof_replay(&info));
    findings.extend(checks::rng::check_weak_randomness(&source));
    
    if let Some(circ) = circuit {
        findings.extend(checks::public_inputs::check_public_input_binding(&source, circ));
    }
    
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replay_vulnerability() {
        let sol = r#"
        contract Verifier {
            function verifyProof(bytes calldata proof) public returns (bool) {
                return true;
            }
        }
        "#;
        let info = extractor::extract_verifier_info(sol);
        let findings = checks::replay::check_proof_replay(&info);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, sentinel_core::VulnKind::ProofReplay);
        assert_eq!(findings[0].severity, sentinel_core::Severity::Critical);
    }

    #[test]
    fn test_no_replay_vulnerability() {
        let sol = r#"
        contract Verifier {
            mapping(bytes32 => bool) public usedProofs;
            function verifyProof(bytes calldata proof) public returns (bool) {
                require(!usedProofs[hash], "Proof already used");
                usedProofs[hash] = true;
                return true;
            }
        }
        "#;
        let info = extractor::extract_verifier_info(sol);
        let findings = checks::replay::check_proof_replay(&info);
        assert_eq!(findings.len(), 0);
    }
}
