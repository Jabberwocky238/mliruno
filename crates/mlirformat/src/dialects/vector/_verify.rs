use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's vector op verifiers that read operand counts
pub(crate) struct Vector;

impl Vector {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len() && op.ty.results.len() == op.results.len();
        if op.name == "vector.mask"
            && let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
            && let Some(b) = ir.blocks(*r).first()
            && let Some(y) = ir.node(*b).ops.last()
            && y.name == "vector.yield"
            && y.operands.len() != op.results.len()
        {
            return Err("expects number of results to match mask region yielded values".into());
        }
        if op.name == "vector.create_mask"
            && op.operands.len() != 1
            && matches!(op.ty.results.first(), Some(crate::Type::Shaped(s)) if s.shape.as_ref().is_some_and(|d| d.is_empty()))
        {
            return Err("must specify exactly one operand for 0-D create_mask".into());
        }
        if op.name == "vector.from_elements"
            && typed
            && let Some(r) = op.ty.results.first()
            && (r.element_count() != Some(op.operands.len()) || op.ty.inputs.iter().any(|t| t != r.element_type()))
        {
            return Err("failed to verify that shaped type 'dest' matches 'elements' element count and types".into());
        }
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Vector {
    #[inline]
    fn namespace(&self) -> &str {
        "vector"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
