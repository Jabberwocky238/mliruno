use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, DialectRules, Invalid, Operation, VerifyCx};

/// The checks of MLIR's sparse_tensor op verifiers that read operand counts and attributes
pub(crate) struct SparseTensor;

impl SparseTensor {
    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "sparse_tensor.iterate" | "sparse_tensor.coiterate" if crate::op::operand_group(v, op, "init_args").is_some_and(|n| n != op.results.len()) => {
                Err("mismatch in number of loop-carried values and defined values".into())
            }
            "sparse_tensor.concatenate" if op.operands.len() < 2 => Err("Need at least two tensors to concatenate.".into()),
            "sparse_tensor.storage_specifier.get" | "sparse_tensor.storage_specifier.set" => {
                let kind = crate::op::prop(op, "specifierKind").map(|a| a.to_string()).unwrap_or_default();
                let val = kind.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w == "val_mem_sz");
                if !kind.is_empty() && !val && crate::op::prop(op, "level").is_none() {
                    return Err("missing level argument".into());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

impl DialectRules for SparseTensor {
    #[inline]
    fn namespace(&self) -> &str {
        "sparse_tensor"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
