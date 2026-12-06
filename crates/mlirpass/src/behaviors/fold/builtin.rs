//! builtin 方言的折叠（MLIR `BuiltinDialect.cpp`）。

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::builtin;

use alloc::vec::Vec;

use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<builtin::UnrealizedConversionCast>();
}

impl<'a> Fold<'a> for builtin::UnrealizedConversionCast {
    /// 输入输出类型相同 → 输入；cast(cast(x))，内层的结果正好是外层的全部输入、内层的输入类型正好是外层的输出类型 → x
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let same = |vs: &[ValueId]| vs.len() == self.outputs.len() && vs.iter().zip(&self.outputs).all(|(&v, t)| ssa.value_type(v) == t);
        if same(&self.inputs) {
            return Some(self.inputs.iter().map(|&v| Folded::Value(v)).collect());
        }
        let inner_op = ssa.defining_op(*self.inputs.first()?)?;
        let inner = ssa.get::<builtin::UnrealizedConversionCast>(inner_op)?;
        (ssa.results(inner_op) == self.inputs.as_slice() && same(&inner.inputs)).then_some(())?;
        Some(inner.inputs.iter().map(|&v| Folded::Value(v)).collect())
    }
}
