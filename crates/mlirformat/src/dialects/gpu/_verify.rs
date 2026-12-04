use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's gpu op verifiers that read operand groups
pub(crate) struct Gpu;

impl Gpu {
    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "gpu.barrier" => {
                let named = crate::op::operand_group(v, op, "named_barrier").unwrap_or(0) > 0;
                let workgroup = crate::op::prop(op, "scope").is_none_or(|a| a.to_string().contains("workgroup"));
                if named && !workgroup {
                    return Err("named barriers require workgroup scope".into());
                }
            }
            "gpu.alloc" => {
                // a memref of no layout has no symbol
                if let (Some(sizes), Some(crate::Type::Shaped(s))) = (crate::op::operand_segments(op), op.ty.results.first())
                    && s.extras.is_empty()
                    && sizes.get(2).is_some_and(|n| *n != 0)
                {
                    return Err("symbol operand count does not equal memref symbol count".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Gpu {
    #[inline]
    fn namespace(&self) -> &str {
        "gpu"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
