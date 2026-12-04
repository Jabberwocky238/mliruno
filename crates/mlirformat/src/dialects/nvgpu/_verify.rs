use alloc::format;
use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, Verifier};

/// The checks of MLIR's nvgpu op verifiers that read operand counts
pub(crate) struct Nvgpu;

impl Nvgpu {
    fn why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        if matches!(&*op.name, "nvgpu.extf" | "nvgpu.truncf")
            && let (Some(a), Some(b)) = (op.ty.inputs.first(), op.ty.results.first())
        {
            let vector = |t: &crate::Type<'_>| matches!(t, crate::Type::Shaped(s) if s.kind == crate::ShapedKind::Vector);
            if vector(a) != vector(b) {
                return Err(format!("input and output must both be scalars or both be vectors, got '{a}' and '{b}'"));
            }
        }
        if op.name == "nvgpu.device_async_copy" {
            if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 2, 3) {
                return Err(format!("expected {rank} source indices, got {n}"));
            }
            if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 0, 1) {
                return Err(format!("expected {rank} destination indices, got {n}"));
            }
        }
        Ok(())
    }
}

impl DialectRules for Nvgpu {
    #[inline]
    fn namespace(&self) -> &str {
        "nvgpu"
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
