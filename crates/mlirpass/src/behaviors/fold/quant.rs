//! quant 方言的折叠（MLIR `QuantOps.cpp`）：互逆的一对转换（`qcast` 后 `dcast`、`dcast` 后 `qcast`、两次 `scast`）在类型
//! 对得上时直接取最初的值。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, ValueId};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::quant;

use super::{Fold, Folded};

/// `input` 是 `T` 转来的、`T` 的输入与 `op` 的结果同类型时取那个输入
fn inverse<'a, T: mlircontext::Op>(ssa: &StaticSingleAssignment<'_>, op: OpId, input: ValueId, src: impl Fn(&T) -> ValueId) -> Option<Vec<Folded>> {
    let d = ssa.value(input).defining::<T>()?;
    let v = src(&d);
    (ssa.value(v).ty() == ssa.value(ssa.op(op).results()[0]).ty()).then(|| vec![Folded::Value(v)])
}

impl<'a> Fold<'a> for quant::DequantizeCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        inverse::<quant::QuantizeCastOp>(ssa, op, self.input, |d| d.input)
    }
}

impl<'a> Fold<'a> for quant::QuantizeCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        inverse::<quant::DequantizeCastOp>(ssa, op, self.input, |d| d.input)
    }
}

impl<'a> Fold<'a> for quant::StorageCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        inverse::<quant::StorageCastOp>(ssa, op, self.input, |d| d.input)
    }
}
