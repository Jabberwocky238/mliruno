//! llvm 方言的折叠与常量物化（MLIR `LLVMDialect.cpp`）。
//!
//! `llvm.mlir.constant` 的值就是它的 `value`（`ConstantOp::fold`），canonicalize 因此能把它当常量合并、提到入口块。
//! 常量物化同 `LLVMDialect::materializeConstant`：整数、浮点、元素常量建 `llvm.mlir.constant`。
//! `llvm.extractvalue` 沿 `insertvalue` 链取值（`ExtractValueOp::fold`）：位置相同得插入的值，一方是另一方的前缀
//! 就停，不相交的接着往链上找（上游此时会就地把容器换成链上更早的值，这里不改）。
//! `llvm.mlir.poison` / `undef` 的值是 `#llvm.poison` / `#llvm.undef`，物化回同样的 op（`materializeConstant`）。
//! `llvm.bitcast` 同类型得原值、来回转换得原值（`foldChainableCast`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, IntoStatic, OpId, Str, Type};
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

/// MLIR `foldChainableCast`：同类型的转换得原值；`bitcast(bitcast(x : T0 → T1) → T0)` 得 `x`（上游另会把
/// `bitcast(bitcast(x : T0 → T1) → T2)` 就地改成 `bitcast(x → T2)`，这里不改）
impl<'a> Fold<'a> for llvm::BitcastOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        if *ssa.value(self.arg).ty() == self.res {
            return Some(alloc::vec![Folded::Value(self.arg)]);
        }
        let prev = ssa.value(self.arg).defining::<llvm::BitcastOp>()?;
        (*ssa.value(prev.arg).ty() == self.res).then(|| alloc::vec![Folded::Value(prev.arg)])
    }
}

/// `#llvm.poison` / `#llvm.undef`（MLIR `LLVM::PoisonAttr` / `UndefAttr`，与 `#ub.poison` 不同）
fn marker(name: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Owned(name.into()), body: None, params: Vec::new() }), ty: None }
}

fn is_marker(a: &Attribute<'_>, name: &str) -> bool {
    matches!(a, Attribute::Extended { ext, .. } if ext.name == name && ext.body.is_none())
}

/// `llvm.mlir.poison` 的值是 `#llvm.poison`（`PoisonOp::fold`），因此算常量，canonicalize 合并、上提它
impl<'a> Fold<'a> for llvm::PoisonOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(marker("llvm.poison"))])
    }
}

/// `llvm.mlir.undef` 的值是 `#llvm.undef`（`UndefOp::fold`）
impl<'a> Fold<'a> for llvm::UndefOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(marker("llvm.undef"))])
    }
}

impl<'a> Materialize<'a> for llvm::PoisonOp {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        is_marker(value, "llvm.poison").then(|| Self { res: ty.clone().into_static(), ..Default::default() })
    }
}

impl<'a> Materialize<'a> for llvm::UndefOp {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        is_marker(value, "llvm.undef").then(|| Self { res: ty.clone().into_static(), ..Default::default() })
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
