//! llvm 方言的折叠与常量物化（MLIR `LLVMDialect.cpp`）。
//!
//! `llvm.mlir.constant` 的值就是它的 `value`（`ConstantOp::fold`），canonicalize 因此能把它当常量合并、提到入口块。
//! 常量物化同 `LLVMDialect::materializeConstant`：整数、浮点、元素常量建 `llvm.mlir.constant`。
//! `llvm.extractvalue` 沿 `insertvalue` 链取值（`ExtractValueOp::fold`）：位置相同得插入的值，一方是另一方的前缀
//! 就停，不相交的接着往链上找（上游此时会就地把容器换成链上更早的值，这里不改）。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::llvm;

use super::{Fold,  Folded, Materialize};

impl<'a> Fold<'a> for llvm::ConstantOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Fold<'a> for llvm::ExtractValueOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let want = self.position.dense_values()?;
        let mut c = self.container;
        while let Some(ins) = ssa.value(c).defining::<llvm::InsertValueOp>() {
            let at = ins.position.dense_values()?;
            if at == want {
                return Some(alloc::vec![Folded::Value(ins.value)]);
            }
            let n = at.len().min(want.len());
            if at[..n] == want[..n] {
                return None;
            }
            c = ins.container;
        }
        None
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
