use clap::{Parser, Subcommand};
use sentinel_core::{Reporter, Severity, TextReporter, JsonReporter, SarifReporter};
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a ZK circuit for vulnerabilities
    Scan {
        /// Path to the circuit file (.circom or .nr)
        circuit_path: PathBuf,

        /// Optional path to the Solidity verifier contract
        #[arg(long)]
        solidity: Option<PathBuf>,

        /// Language of the circuit (circom or noir). Default: auto-detect
        #[arg(long)]
        lang: Option<String>,

        /// Enable mutation fuzzer (default: off)
        #[arg(long)]
        fuzz: bool,

        /// Number of fuzzing rounds
        #[arg(long, default_value_t = 10000)]
        fuzz_rounds: usize,

        /// Output format (sarif, text, json)
        #[arg(long, default_value = "text")]
        output: String,

        /// Comma-separated list of severities to fail on (exit code 1)
        #[arg(long, default_value = "critical,high")]
        fail_on: String,

        /// Write report to file instead of stdout
        #[arg(long)]
        out_file: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Scan {
            circuit_path,
            solidity,
            lang: _,
            fuzz,
            fuzz_rounds,
            output,
            fail_on,
            out_file,
        } => {
            // 1. Parse circuit
            let circuit = match sentinel_circom::parse_circom_file(circuit_path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Error parsing circuit: {}", e);
                    process::exit(2);
                }
            };

            let mut findings = Vec::new();

            // 2. Run static analyzers
            findings.extend(sentinel_circom::analyzers::run_all(&circuit));

            // 3. Run fuzzer if enabled
            if *fuzz {
                let config = sentinel_fuzzer::FuzzConfig {
                    rounds: *fuzz_rounds,
                    ..Default::default()
                };
                findings.extend(sentinel_fuzzer::fuzz(&circuit, config));
            }

            // 4. Run Solidity analyzer if provided
            if let Some(sol_path) = solidity {
                match sentinel_solidity::analyze_verifier(sol_path, Some(&circuit)) {
                    Ok(sol_findings) => findings.extend(sol_findings),
                    Err(e) => {
                        eprintln!("Error analyzing Solidity verifier: {}", e);
                        process::exit(2);
                    }
                }
            }

            // 5. Report findings
            let reporter: Box<dyn Reporter> = match output.as_str() {
                "json" => Box::new(JsonReporter { out_file: out_file.clone() }),
                "sarif" => Box::new(SarifReporter { out_file: out_file.clone() }),
                _ => Box::new(TextReporter { file_name: circuit_path.display().to_string() }),
            };

            if let Err(e) = reporter.report(&findings) {
                eprintln!("Error reporting findings: {}", e);
                process::exit(2);
            }

            // 6. Check fail-on severities
            let fail_severities: Vec<Severity> = fail_on.split(',').filter_map(|s| {
                match s.trim().to_lowercase().as_str() {
                    "critical" => Some(Severity::Critical),
                    "high" => Some(Severity::High),
                    "medium" => Some(Severity::Medium),
                    "low" => Some(Severity::Low),
                    "info" => Some(Severity::Info),
                    _ => None,
                }
            }).collect();

            let should_fail = findings.iter().any(|f| fail_severities.contains(&f.severity));
            if should_fail {
                process::exit(1);
            } else {
                process::exit(0);
            }
        }
    }
}
