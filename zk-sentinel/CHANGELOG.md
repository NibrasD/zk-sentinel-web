# Changelog

## [0.1.0] - 2026-03-29

### Added
- Core engine with ZkCircuit IR and BN254 field arithmetic.
- Circom parser and lowering to ZkCircuit IR.
- Static analyzers for:
  - Under-constrained signals
  - Over-constrained circuits
  - Field overflow
  - Assert vs Constraint misuse
- Mutation fuzzer using TCCT to detect hidden under-constrained bugs.
- Solidity verifier analyzer to detect:
  - Proof replay vulnerabilities
  - Weak public input bindings
  - Weak randomness sources
- CLI tool with Text, JSON, and SARIF reporters.
- GitHub Action for CI integration.
