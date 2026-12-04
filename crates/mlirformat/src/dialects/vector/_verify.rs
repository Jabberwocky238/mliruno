use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, Verifier};

/// The checks of MLIR's vector op verifiers that read operand counts
pub(crate) struct Vector;

impl Vector {
    fn why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        // the ops of `requires N indices`: the operand groups of the memref and of its indices
        let at = match &*op.name {
            "vector.load" | "vector.maskedload" | "vector.maskedstore" | "vector.gather" | "vector.scatter" | "vector.expandload" | "vector.compressstore" => (0, 1),
            "vector.store" => (1, 2),
            _ => return Ok(()),
        };
        if let Some((rank, _)) = crate::op::index_count_mismatch(v, op, at.0, at.1) {
            return Err(format!("requires {rank} indices"));
        }
        Ok(())
    }
}

impl DialectRules for Vector {
    #[inline]
    fn namespace(&self) -> &str {
        "vector"
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
