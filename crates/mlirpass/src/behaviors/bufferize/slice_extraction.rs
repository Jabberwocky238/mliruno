//! 插入切片对应的子集提取（上游 `InsertSliceLikeOpSubsetInsertionOpInterface` 的 `buildSubsetExtraction` /
//! `getValuesNeededToBuildSubsetExtraction`）：从目的里按同样的偏移 / 大小 / 步长 `tensor.extract_slice`，类型取源的。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::tensor;

use super::Bufferizer;

/// 插入切片的各部件
pub(super) struct SliceExtraction<'s> {
    pub(super) dest: ValueId,
    pub(super) offsets: &'s [ValueId],
    pub(super) sizes: &'s [ValueId],
    pub(super) strides: &'s [ValueId],
    pub(super) statics: [&'s Attribute<'static>; 3],
}

impl SliceExtraction<'_> {
    /// 在 `before` 前建提取，结果类型 `ty`（插入的源的类型）
    pub(super) fn build(&self, b: &mut Bufferizer<'_, '_, '_>, ty: Type<'static>, before: OpId) -> ValueId {
        let e = tensor::ExtractSliceOp {
            source: self.dest,
            offsets: self.offsets.to_vec(),
            sizes: self.sizes.to_vec(),
            strides: self.strides.to_vec(),
            static_offsets: self.statics[0].clone(),
            static_sizes: self.statics[1].clone(),
            static_strides: self.statics[2].clone(),
            result: b.ssa().interners().legacy_ty(&ty),
            ..Default::default()
        };
        b.rw().create_value(&e, before)
    }

    pub(super) fn values(&self) -> Vec<ValueId> {
        core::iter::once(self.dest).chain(self.offsets.iter().copied()).chain(self.sizes.iter().copied()).chain(self.strides.iter().copied()).collect()
    }
}
