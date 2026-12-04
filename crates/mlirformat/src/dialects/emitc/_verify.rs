use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's emitc op verifiers on their operands' types
pub(crate) struct Emitc;

impl Emitc {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(_v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if op.name == "emitc.subscript"
            && op.ty.inputs.len() == op.operands.len()
            && let Some(t) = op.ty.inputs.first()
        {
            // `!emitc.array<2x3xT>`: its rank
            let text = t.to_string();
            if let Some(body) = text.trim().strip_prefix("!emitc.array<").and_then(|b| b.strip_suffix('>')) {
                let rank = body.split('x').take_while(|d| d.trim().parse::<u64>().is_ok()).count();
                let n = op.operands.len() - 1;
                if n != rank {
                    return Err(format!("on array operand requires number of indices ({n}) to match the rank of the array type ({rank})"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Emitc {
    #[inline]
    fn namespace(&self) -> &str {
        "emitc"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
