//! 新建 `memref.extract_strided_metadata` 的 op 结构体（结果类型按源 memref 推出）。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{ShapedKind, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::memref;
use mlircontext::StaticSingleAssignment;

pub(crate) struct StridedMetadata;

impl StridedMetadata {
    /// `source`（类型 `ty`）的 `extract_strided_metadata`；返回 op 与秩。基址是同元素类型、同内存空间的 0 维 memref
    pub(crate) fn op(ssa: &StaticSingleAssignment<'_>, source: ValueId, ty: Ty) -> Option<(memref::ExtractStridedMetadataOp, usize)> {
        let ctx = ssa.ctx();
        let s = Shaped::of(Shaped::memref(ty, ctx)?, ctx);
        let rank = s.shape.as_ref()?.len();
        let base_buffer = ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new().into()), elem: s.elem.clone(), extras: s.memory_space().cloned().into_iter().collect().into() });
        let base_buffer = base_buffer;
        let op = memref::ExtractStridedMetadataOp { source, base_buffer, offset: Ty::INDEX, sizes: alloc::vec![Ty::INDEX; rank], strides: alloc::vec![Ty::INDEX; rank], ..Default::default() };
        Some((op, rank))
    }
}
