//! llvm 方言的折叠与常量物化（MLIR `LLVMDialect.cpp`）。
//!
//! `llvm.mlir.constant` 的值就是它的 `value`（`ConstantOp::fold`），canonicalize 因此能把它当常量合并、提到入口块。
//! 常量物化同 `LLVMDialect::materializeConstant`：整数、浮点、元素常量建 `llvm.mlir.constant`。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::llvm;

use super::{Fold, FoldTable, Folded, Materialize};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<llvm::ConstantOp>();
    t.materialize_with::<llvm::ConstantOp>("llvm");
}

impl<'a> Fold<'a> for llvm::ConstantOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for llvm::ConstantOp {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        if !matches!(value, Attribute::Bool(_) | Attribute::Int { .. } | Attribute::Float { .. } | Attribute::Builtin { .. }) {
            return None;
        }
        Some(Self {
            value: value.clone(),
            res: ty.clone().into_static(),
            ..Default::default()
        })
    }
}
