use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's x86 op verifiers that count indices
pub(crate) struct X86;

impl X86 {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if matches!(&*op.name, "x86.amx.tile_load" | "x86.amx.tile_store")
            && let Some((rank, _)) = crate::op::index_count_mismatch(v, op, 0, 1)
        {
            return Err(format!("requires {rank} indices"));
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for X86 {
    #[inline]
    fn namespace(&self) -> &str {
        "x86"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
