use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's memref op verifiers that read operand counts
pub(crate) struct Memref;

impl Memref {
    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "memref.distinct_objects" if op.ty.inputs != op.ty.results => return Err("operand types and result types must match".into()),
            "memref.dma_start" if op.operands.len() < 4 => return Err("expected at least 4 operands".into()),
            "memref.prefetch" | "memref.generic_atomic_rmw" => {
                if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 0, 1) {
                    return Err(format!("invalid number of indices for accessed memref, expected {rank} but got {n}"));
                }
            }
            "memref.dma_wait" => {
                if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 0, 1) {
                    return Err(format!("expected tagIndices to have the same number of elements as the tagMemRef rank, expected {rank}, but got {n}"));
                }
            }
            "memref.alloc" | "memref.alloca" => {
                // a memref of no layout has no symbol
                if let (Some(sizes), Some(crate::Type::Shaped(s))) = (crate::op::operand_segments(op), op.ty.results.first())
                    && s.extras.is_empty()
                    && let Some(n) = sizes.get(1).filter(|n| **n != 0)
                {
                    return Err(format!("symbol operand count does not equal memref symbol count: expected 0, got {n}"));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Memref {
    #[inline]
    fn namespace(&self) -> &str {
        "memref"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
