//! Core engine for ZK-Sentinel.

pub mod error;
pub mod field;
pub mod circuit;
pub mod vulnerability;
pub mod reporter;

pub use error::{SentinelError, Result};
pub use field::FieldElement;
pub use circuit::{Signal, SignalKind, Constraint, ZkCircuit, WitnessMap};
pub use vulnerability::{VulnKind, Vulnerability, Severity};
pub use reporter::{Reporter, TextReporter, JsonReporter, SarifReporter};
