use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's pdl op verifiers that read operand counts and regions
pub(crate) struct Pdl;

impl Pdl {
    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "pdl.apply_native_constraint" if op.operands.is_empty() => Err("expected at least one argument".into()),
            "pdl.rewrite" => {
                let empty = match (v.ir(), op.regions.first()) {
                    (Some(ir), Some(r)) => ir.blocks(*r).is_empty(),
                    (_, None) => true,
                    (None, _) => false,
                };
                if crate::op::prop(op, "name").is_none() && empty {
                    return Err("expected rewrite region to be non-empty if external name is not specified".into());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

impl DialectRules for Pdl {
    #[inline]
    fn namespace(&self) -> &str {
        "pdl"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
