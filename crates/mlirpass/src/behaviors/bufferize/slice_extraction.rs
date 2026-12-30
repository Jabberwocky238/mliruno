//! 插入切片对应的子集提取（上游 `InsertSliceLikeOpSubsetInsertionOpInterface` 的 `buildSubsetExtraction` /
//! `getValuesNeededToBuildSubsetExtraction`）：从目的里按同样的偏移 / 大小 / 步长 `tensor.extract_slice`，类型取源的。

use alloc::vec::Vec;

use mlircontext::{Attr, Context, OpId, Ty, ValueId};
use mlirformat::dialects::{memref, tensor};

use crate::BufferizeError;
use super::view_types::ViewTypes;
use super::{Bufferizer, Slice};

/// 插入 / 取出切片的各部件；取出的 `dest` 是它的源
pub(super) struct SliceExtraction<'s> {
    pub(super) dest: ValueId,
    pub(super) offsets: &'s [ValueId],
    pub(super) sizes: &'s [ValueId],
    pub(super) strides: &'s [ValueId],
    pub(super) statics: [Attr; 3],
}

impl<'s> From<&'s tensor::InsertSliceOp> for SliceExtraction<'s> {
    fn from(o: &'s tensor::InsertSliceOp) -> Self {
        Self { dest: o.dest, offsets: &o.offsets, sizes: &o.sizes, strides: &o.strides, statics: [o.static_offsets, o.static_sizes, o.static_strides] }
    }
}

impl<'s> From<&'s tensor::ParallelInsertSliceOp> for SliceExtraction<'s> {
    fn from(o: &'s tensor::ParallelInsertSliceOp) -> Self {
        Self { dest: o.dest, offsets: &o.offsets, sizes: &o.sizes, strides: &o.strides, statics: [o.static_offsets, o.static_sizes, o.static_strides] }
    }
}

impl<'s> From<&'s tensor::ExtractSliceOp> for SliceExtraction<'s> {
    fn from(o: &'s tensor::ExtractSliceOp) -> Self {
        Self { dest: o.source, offsets: &o.offsets, sizes: &o.sizes, strides: &o.strides, statics: [o.static_offsets, o.static_sizes, o.static_strides] }
    }
}

impl SliceExtraction<'_> {
    /// 访问的子集
    pub(super) fn slice(&self, ctx: &Context) -> Slice {
        Slice::new(ctx, self.statics, [self.offsets, self.sizes, self.strides])
    }

    /// 缓冲区 `source` 上的同一块，类型 `result`
    pub(super) fn subview(&self, source: ValueId, result: Ty) -> memref::SubViewOp {
        memref::SubViewOp {
            source,
            offsets: self.offsets.to_vec(),
            sizes: self.sizes.to_vec(),
            strides: self.strides.to_vec(),
            static_offsets: self.statics[0],
            static_sizes: self.statics[1],
            static_strides: self.statics[2],
            result,
            ..Default::default()
        }
    }

    /// 在 `before` 前建目的缓冲区 `dest` 上插入处的子视图，形状取插入的源 `source` 的
    pub(super) fn view_of(&self, b: &mut Bufferizer<'_, '_, '_>, dest: ValueId, source: ValueId, before: OpId) -> Result<ValueId, BufferizeError> {
        let ctx = b.rw().ctx();
        let dest_ty = b.ssa().value(dest).ty();
        let [o, s, st] = self.slice(ctx).statics();
        let shape = ViewTypes::shape_of(ctx, b.ssa().value(source).ty()).ok_or_else(|| BufferizeError::from(""))?;
        let result = ViewTypes::subview(ctx, dest_ty, &o, &s, &st, &shape).ok_or_else(|| BufferizeError::from(""))?;
        Ok(b.rw().create_value(&self.subview(dest, result), before))
    }

    /// 在 `before` 前建提取，结果类型 `ty`（插入的源的类型）
    pub(super) fn build(&self, b: &mut Bufferizer<'_, '_, '_>, ty: Ty, before: OpId) -> ValueId {
        let e = tensor::ExtractSliceOp {
            source: self.dest,
            offsets: self.offsets.to_vec(),
            sizes: self.sizes.to_vec(),
            strides: self.strides.to_vec(),
            static_offsets: self.statics[0],
            static_sizes: self.statics[1],
            static_strides: self.statics[2],
            result: ty,
            ..Default::default()
        };
        b.rw().create_value(&e, before)
    }

    pub(super) fn values(&self) -> Vec<ValueId> {
        core::iter::once(self.dest).chain(self.offsets.iter().copied()).chain(self.sizes.iter().copied()).chain(self.strides.iter().copied()).collect()
    }
}
