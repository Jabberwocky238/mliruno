//! [`SsaError`]：建不成 op、借不出 op 的原因
use core::fmt;

use mlircontext::OpId;

/// Why an op cannot be made, or an op cannot be lent
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsaError {
    /// An op lent ([`SsaCfg::lend`]) is in a block, has no operand, result or successor, and
    /// nothing in its regions uses a value from outside
    NotLendable { op: OpId, why: &'static str },
    /// The SSA given back to [`SsaCfg::unlend`] holds no op lent from this one
    NotLent,
    /// An op struct written back ([`SsaCfg::update`] / [`SsaCfg::rewrite`]) does not fit the op
    Mismatch { op: OpId, why: &'static str },
}

impl fmt::Display for SsaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SsaError::NotLendable { why, .. } => write!(f, "the op cannot be lent: {why}"),
            SsaError::NotLent => f.write_str("no op lent from this IR"),
            SsaError::Mismatch { why, .. } => write!(f, "the op struct does not fit the op: {why}"),
        }
    }
}
