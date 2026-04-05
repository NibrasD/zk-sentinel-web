//! Error types for ZK-Sentinel.

use thiserror::Error;

/// Errors that can occur in ZK-Sentinel.
#[derive(Error, Debug)]
pub enum SentinelError {
    /// Error parsing a circuit or verifier.
    #[error("Failed to parse: {0}")]
    ParseError(String),

    /// Error related to circuit constraints.
    #[error("Constraint error: {0}")]
    ConstraintError(String),

    /// Error from the SMT solver.
    #[error("Solver error: {0}")]
    SolverError(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// Feature not supported.
    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),
}

/// Result type for ZK-Sentinel.
pub type Result<T> = std::result::Result<T, SentinelError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = SentinelError::ParseError("invalid syntax".to_string());
        assert_eq!(err.to_string(), "Failed to parse: invalid syntax");
    }
}
