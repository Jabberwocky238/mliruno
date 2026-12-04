use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, Invalid, Operation, VerifyCx};

/// The checks of MLIR's transform op verifiers that count operands, block arguments and yields
pub(crate) struct Transform;

pub(super) const YIELD_COUNT: &str = "expected terminator to have as many operands as the parent op has results";

impl Transform {
    /// The last op of region `r`'s first block, and that block's argument count
    pub(super) fn body<'x>(v: &VerifyCx<'_, 'x>, op: &Operation<'_>, r: usize) -> Option<(Option<&'x Operation<'x>>, usize)> {
        let ir = v.ir()?;
        let b = *ir.blocks(*op.regions.get(r)?).first()?;
        let node = ir.node(b);
        Some((node.ops.last(), node.args.len()))
    }


}

