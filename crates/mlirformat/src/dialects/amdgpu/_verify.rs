use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, ShapedKind, Type, Verifier};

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
    /// The size of each operand group: by `operandSegmentSizes`, or with one variadic group
    fn groups(v: &Verifier<'_>, op: &Operation<'_>) -> Option<Vec<usize>> {
        if let Some(sizes) = crate::op::operand_segments(op) {
            return Some(sizes);
        }
        let schema = (v.opt.template(&op.name)?.schema)();
        let fields: Vec<bool> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).map(|f| f.variadic).collect();
        let fixed = fields.iter().filter(|x| !**x).count();
        match fields.iter().filter(|x| **x).count() {
            0 => Some(alloc::vec![1; fields.len()]),
            1 => {
                let rest = op.operands.len().checked_sub(fixed)?;
                Some(fields.iter().map(|x| if *x { rest } else { 1 }).collect())
            }
            _ => None,
        }
    }

    fn why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        let Some((_, pairs)) = INDEXED.iter().find(|(n, _)| *n == op.name) else { return Ok(()) };
        if op.ty.inputs.len() != op.operands.len() {
            return Ok(());
        }
        let Some(sizes) = Self::groups(v, op) else { return Ok(()) };
        for (memref, indices, word) in *pairs {
            let (Some(m), Some(n)) = (sizes.get(*memref), sizes.get(*indices)) else { continue };
            if *m != 1 {
                continue;
            }
            let at: usize = sizes[..*memref].iter().sum();
            if let Some(Type::Shaped(s)) = op.ty.inputs.get(at)
                && s.kind == ShapedKind::MemRef
                && let Some(rank) = s.shape.as_ref().map(Vec::len)
                && rank != *n
            {
                return Err(format!("expected {rank} {word} indices, got {n}"));
            }
        }
        Ok(())
    }
}

impl DialectRules for Amdgpu {
    #[inline]
    fn namespace(&self) -> &str {
        "amdgpu"
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}
