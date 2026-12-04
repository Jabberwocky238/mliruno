use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};

/// The checks of MLIR's AMDGPU op verifiers that read operand counts
pub(crate) struct Amdgpu;

/// `verifyIndexCount`'s ops: the operand groups (by place) of a memref and of its indices, and
/// the word its error names them by
const INDEXED: &[(&str, &[(usize, usize, &str)])] = &[
    ("amdgpu.ds_async_barrier_arrive", &[(0, 1, "barrier")]),
    ("amdgpu.ds_barrier_arrive", &[(0, 1, "barrier")]),
    ("amdgpu.ds_barrier_init", &[(0, 1, "barrier")]),
    ("amdgpu.ds_barrier_poll_state", &[(0, 1, "barrier")]),
    ("amdgpu.gather_to_lds", &[(0, 1, "source"), (2, 3, "destination")]),
    ("amdgpu.global_load_async_to_lds", &[(0, 1, "source"), (2, 3, "destination")]),
    ("amdgpu.global_prefetch", &[(0, 1, "source")]),
    ("amdgpu.global_transpose_load", &[(0, 1, "source")]),
    ("amdgpu.make_dma_base", &[(0, 1, "global"), (2, 3, "lds")]),
    ("amdgpu.make_gather_dma_base", &[(0, 1, "global"), (2, 3, "lds")]),
    ("amdgpu.raw_buffer_atomic_cmpswap", &[(2, 3, "buffer")]),
    ("amdgpu.raw_buffer_atomic_fadd", &[(1, 2, "buffer")]),
    ("amdgpu.raw_buffer_atomic_fmax", &[(1, 2, "buffer")]),
    ("amdgpu.raw_buffer_atomic_smax", &[(1, 2, "buffer")]),
    ("amdgpu.raw_buffer_atomic_umin", &[(1, 2, "buffer")]),
    ("amdgpu.raw_buffer_load", &[(0, 1, "buffer")]),
    ("amdgpu.raw_buffer_store", &[(1, 2, "buffer")]),
    ("amdgpu.transpose_load", &[(0, 1, "source")]),
];

impl Amdgpu {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some((_, pairs)) = INDEXED.iter().find(|(n, _)| *n == op.name) else { return Ok(()) };
        for (memref, indices, word) in *pairs {
            if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, *memref, *indices) {
                return Err(format!("expected {rank} {word} indices, got {n}"));
            }
        }
        Ok(())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Amdgpu {
    #[inline]
    fn namespace(&self) -> &str {
        "amdgpu"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
