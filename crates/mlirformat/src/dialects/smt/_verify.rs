use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's smt op verifiers that count operands
pub(crate) struct Smt;

impl Smt {
    pub(super) fn why(_v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if matches!(&*op.name, "smt.distinct" | "smt.eq") && op.operands.len() < 2 {
            return Err(format!("'inputs' must have at least size 2, but got {}", op.operands.len()));
        }
        Ok(())
    }
}

impl DialectRules for Smt {
    #[inline]
    fn namespace(&self) -> &str {
        "smt"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
