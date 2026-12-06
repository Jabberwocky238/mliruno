//! tensor 方言的折叠（MLIR `TensorOps.cpp`）。折出的常量用 `arith.constant` 物化（tensor 方言的 `materializeConstant`）

use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Dim, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, tensor};

use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<tensor::DimOp>().add::<tensor::CastOp>();
    t.materialize_with::<arith::Constant>("tensor");
}

/// 第 `i` 个操作数是标量整数常量时的值
fn int_at(c: &[Option<Attribute<'static>>], i: usize) -> Option<i64> {
    let k = Const::try_from(c.get(i)?.as_ref()?).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

impl<'a> Fold<'a> for tensor::DimOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let index = int_at(c, 1)?;
        let shape = ssa.value_type(self.source).shape()?;
        let i = usize::try_from(index).ok().filter(|&i| i < shape.len())?;
        // 静态维
        if let Dim::Static(n) = shape[i] {
            return Some(alloc::vec![Folded::Attr(Const::int(ApInt::new(64, i128::from(n)), Type::Index).into())]);
        }
        let def = ssa.defining_op(self.source)?;
        // tensor.generate 的动态大小
        if let Some(g) = ssa.get::<tensor::GenerateOp>(def) {
            let k = shape[..i].iter().filter(|d| matches!(d, Dim::Dynamic)).count();
            return Some(alloc::vec![Folded::Value(*g.dynamic_extents.get(k)?)]);
        }
        // 不降秩的 tensor.extract_slice 的动态大小
        if let Some(s) = ssa.get::<tensor::ExtractSliceOp>(def) {
            let src_rank = ssa.value_type(s.source).shape()?.len();
            let sizes = s.static_sizes.dense_values()?;
            if s.result.shape()?.len() == src_rank && sizes.get(i) == Some(&i64::MIN) {
                let k = sizes[..i].iter().filter(|&&x| x == i64::MIN).count();
                return Some(alloc::vec![Folded::Value(*s.sizes.get(k)?)]);
            }
        }
        None
    }
}

/// 源与结果类型相同的 cast 折成源（MLIR 里 `CastOpInterface` 的通用折叠 `foldCastInterfaceOp`）
impl<'a> Fold<'a> for tensor::CastOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        (*ssa.value_type(self.source) == self.dest).then(|| alloc::vec![Folded::Value(self.source)])
    }
}
