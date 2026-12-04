use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's tensor op verifiers that read operand counts and attributes
pub(crate) struct Tensor;

impl Tensor {
    fn why(_v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "tensor.concat" if op.operands.is_empty() => Err("requires at least one input".into()),
            "tensor.scatter" if !crate::op::has_prop(op, "unique") => Err("requires 'unique' attribute to be set".into()),
            _ => Ok(()),
        }
    }
}

impl DialectRules for Tensor {
    #[inline]
    fn namespace(&self) -> &str {
        "tensor"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
