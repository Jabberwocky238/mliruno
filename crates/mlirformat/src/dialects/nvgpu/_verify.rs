use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's nvgpu op verifiers that read operand counts
pub(crate) struct Nvgpu;

impl Nvgpu {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if matches!(&*op.name, "nvgpu.tma.async.load" | "nvgpu.tma.async.store")
            && let Some(n) = v.ssa().spec(op).operands.iter().position(|g| g.name == "coordinates").map(|k| v.ssa().operand_group(op, k).len())
        {
            // the rank of the descriptor's `tensor = memref<..>`
            let rank = op.ty.inputs.iter().find_map(|t| {
                let text = t.to_string();
                let rest = text.split_once("tensor = memref<")?.1;
                Some(rest.split('x').take_while(|d| d.trim() == "?" || d.trim().parse::<u64>().is_ok()).count())
            });
            if n > 5 {
                return Err("Maximum 5 coordinates are supported.".into());
            }
            if rank.is_some_and(|r| r != n) {
                return Err("number of coordinates do not match with the rank of tensor descriptor map.".into());
            }
        }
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Nvgpu {
    #[inline]
    fn namespace(&self) -> &str {
        "nvgpu"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
