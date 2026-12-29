//! 缓冲区之间的转换：能保证成功时 `memref.cast`，否则分配再拷贝；以及 `to_buffer(to_tensor(x))` 的化简
//! （上游 `castOrReallocMemRefValue` / `foldToBufferToTensorPair`）。缓冲化与 bufferization 方言的规范化共用。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, bufferization, memref};

use super::memref_cast::MemRefCast;
use crate::Rewriter;

/// 缓冲区转换；`alignment` 为新分配的对齐（0 为不写）
pub(crate) struct BufferCast<'r, 's, 'a> {
    pub(crate) rw: &'r mut Rewriter<'s, 'a>,
    pub(crate) alignment: u64,
}

impl BufferCast<'_, '_, '_> {
    /// 能保证转换成功时 `memref.cast`，否则分配新缓冲区再拷贝（上游 `castOrReallocMemRefValue`）
    pub(crate) fn cast_or_realloc(&mut self, v: ValueId, dest: Ty, before: OpId) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let src = self.rw.ssa().value(v).ty();
        if ctx.elem(src) != ctx.elem(dest) || Shaped::of(src, ctx).and_then(|s| s.shape).map(<[_]>::len) != Shaped::of(dest, ctx).and_then(|s| s.shape).map(<[_]>::len) {
            return None;
        }
        if MemRefCast::compatible(ctx, src, dest) && MemRefCast::guaranteed(ctx, src, dest) {
            return Some(self.rw.create_value(&memref::CastOp { source: v, dest: dest, ..Default::default() }, before));
        }
        let mut dynamic = Vec::new();
        for (i, d) in Shaped::of(dest, ctx).and_then(|s| s.shape).unwrap_or_default().iter().enumerate() {
            if matches!(d, mlircontext::Dim::Dynamic) {
                let index = self.rw.create_value(&arith::Constant { value: ctx.integer(i128::from(i as i64), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, before);
                dynamic.push(self.rw.create_value(&memref::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before));
            }
        }
        let alignment = (self.alignment != 0).then(|| ctx.integer(i128::from(self.alignment as i64), Ty::I64));
        let memref_ty = dest;
        let copy = self.rw.create_value(&memref::AllocOp { dynamic_sizes: dynamic, alignment, memref: memref_ty, ..Default::default() }, before);
        self.rw.create(&memref::CopyOp { source: v, target: copy, ..Default::default() }, before);
        Some(copy)
    }

    /// `to_buffer(to_tensor(x))` 化成 `x`，类型不同时加转换（上游 `foldToBufferToTensorPair`）；成功返回 `true`
    pub(crate) fn fold_to_buffer(&mut self, op: OpId) -> bool {
        let ctx = self.rw.ctx();
        let Some(tb) = self.rw.ssa().op(op).get::<bufferization::ToBufferOp>() else { return false };
        let Some(tt) = self.rw.ssa().value(tb.tensor).defining::<bufferization::ToTensorOp>() else { return false };
        let src = self.rw.ssa().value(tt.buffer).ty();
        let dest = tb.buffer.clone();
        if src == dest {
            self.rw.replace(op, &[tt.buffer]);
            return true;
        }
        let ranked = |t: Ty| Shaped::memref(t, ctx).is_some_and(|m| m.rank().is_some());
        let unranked = |t: Ty| Shaped::memref(t, ctx).is_some_and(|m| !m.rank().is_some());
        let replacement = if ranked(src) && ranked(dest) {
            match self.cast_or_realloc(tt.buffer, dest, op) {
                Some(v) => v,
                None => return false,
            }
        } else if unranked(src) && ranked(dest) {
            return false;
        } else {
            self.rw.create_value(&memref::CastOp { source: tt.buffer, dest: dest, ..Default::default() }, op)
        };
        self.rw.replace(op, &[replacement]);
        true
    }
}
