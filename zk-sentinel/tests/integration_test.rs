use sentinel_circom::parse_circom_file;
use sentinel_circom::analyzers::run_all;
use sentinel_core::{Severity, VulnKind};
use std::path::PathBuf;

#[test]
fn test_underconstrained_transfer() {
    let path = PathBuf::from("tests/fixtures/underconstrained_transfer.circom");
    let circuit = parse_circom_file(&path).expect("Failed to parse circuit");
    
    let findings = run_all(&circuit);
    
    // Assert at least 1 Critical finding (under-constrained output)
    let critical_findings: Vec<_> = findings.iter()
        .filter(|f| f.severity == Severity::Critical && f.kind == VulnKind::UnderConstrained)
        .collect();
        
    assert!(!critical_findings.is_empty(), "Expected at least one critical under-constrained finding");
    
    // Assert location points to new_balance
    assert!(critical_findings[0].location.contains("new_balance"));
}
