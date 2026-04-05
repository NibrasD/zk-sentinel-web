# ZK-Sentinel

ZK-Sentinel is a powerful CLI tool for zero-knowledge circuit security analysis. It detects critical vulnerabilities in Circom and Noir circuits, as well as their Solidity verifier integrations. By combining static analysis with mutation-based fuzzing (TCCT), ZK-Sentinel finds under-constrained bugs, field overflows, and proof replay vulnerabilities that other tools miss.

## Quick Install

```bash
cargo install zk-sentinel
```

## Quick Start

```bash
# 1. Scan a circuit with default text output
zk-sentinel scan circuit.circom

# 2. Scan with mutation fuzzer enabled
zk-sentinel scan circuit.circom --fuzz --fuzz-rounds 50000

# 3. Scan circuit + Solidity verifier and output SARIF for CI
zk-sentinel scan circuit.circom --solidity Verifier.sol --output sarif --out-file report.sarif
```

## CLI Reference

```
Usage: zk-sentinel scan <CIRCUIT_PATH> [OPTIONS]

Arguments:
  <CIRCUIT_PATH>  Path to the circuit file (.circom or .nr)

Options:
      --solidity <PATH>      Optional path to the Solidity verifier contract
      --lang <LANG>          Language of the circuit (circom or noir). Default: auto-detect
      --fuzz                 Enable mutation fuzzer (default: off)
      --fuzz-rounds <N>      Number of fuzzing rounds [default: 10000]
      --output <FORMAT>      Output format (sarif, text, json) [default: text]
      --fail-on <SEVERITIES> Comma-separated list of severities to fail on (exit code 1) [default: critical,high]
      --out-file <PATH>      Write report to file instead of stdout
  -h, --help                 Print help
```

## Vulnerability Classes

| Name | Description | Severity | Example |
|------|-------------|----------|---------|
| Under-Constrained | A signal is assigned but never constrained, allowing malicious provers to forge proofs. | Critical | `out <-- in1 * in2;` (missing `===`) |
| Proof Replay | Solidity verifier accepts a proof but does not record it as used, allowing replay attacks. | Critical | Missing `usedProofs[hash] = true;` |
| Assert vs Constraint | `assert()` is used instead of `===`. Asserts are ignored by the prover. | High | `assert(a == b);` instead of `a === b;` |
| Over-Constrained | Constraints that are logically impossible or duplicate. | High | `a === b;` where `a` and `b` are different constants |
| Weak Public Input | Public inputs (like recipient/amount) are not validated in the Solidity verifier. | High | Missing `require(recipient == msg.sender);` |
| Field Overflow | Arithmetic operations or literals that exceed the BN254 scalar field prime. | Medium | `a * b` where both can be `> sqrt(p)` |

## GitHub Actions Integration

Add ZK-Sentinel to your CI pipeline to automatically scan pull requests:

```yaml
name: ZK Security Scan
on: [push, pull_request]

jobs:
  scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: zk-sentinel/zk-sentinel/github-action@main
        with:
          circuits: 'circuits/**/*.circom'
          solidity: 'contracts/Verifier.sol'
```

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

MIT License
