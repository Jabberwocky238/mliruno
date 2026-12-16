//! bufferization 方言的折叠（MLIR `BufferizationOps.cpp` 各 op 的 `fold`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::bufferization;

use super::memref::MemRefCastFold;
use super::{Fold, Folded};

impl<'a> Fold<'a> for bufferization::ToTensorOp {
    /// `to_tensor(to_buffer(t))` → `t`：只在 `to_buffer` 紧挨在前时（近似别名分析）
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let d = ssa.value(self.buffer).defining_op()?;
        let tb = ssa.op(d).get::<bufferization::ToBufferOp>()?;
        (ssa.op(d).next() == Some(op)).then(|| alloc::vec![Folded::Value(tb.tensor)])
    }
}

impl<'a> Fold<'a> for bufferization::ToBufferOp {
    /// `to_buffer(to_tensor(m))` → `m`（类型相同时）
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let tt = ssa.value(self.tensor).defining::<bufferization::ToTensorOp>()?;
        (ssa.value(tt.buffer).ty() == ssa.value(ssa.op(op).result(0)).ty()).then(|| alloc::vec![Folded::Value(tt.buffer)])
    }
}

impl<'a> Fold<'a> for bufferization::CloneOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        None
    }

    /// 可并的 `memref.cast` 操作数换成 cast 的源（上游 `foldMemRefCast`）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let input = MemRefCastFold { ssa }.source(self.input)?;
        Some(Self { input, output: ssa.interners().legacy_ty(ssa.value(ssa.op(op).result(0)).ty()), ..self.clone() })
    }
}
