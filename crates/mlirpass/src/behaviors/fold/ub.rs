//! ub 方言的折叠与常量物化（MLIR `UBOps.cpp`）：`ub.poison` 的值是它的属性，整个是 poison 的值物化成 `ub.poison`。

use mlircontext::{Attribute, Extended, IntoStatic, OpId, Str, Ty, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::ub;

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use super::{Fold,  Folded, Materialize};

/// 整个值都是 poison：`#ub.poison`
pub(super) fn poison() -> Attribute<'static> {
    Attribute::Extended {
        ext: Box::new(Extended {
            name: Str::Owned("ub.poison".into()),
            body: None,
            params: Vec::new()}),
        ty: None}
}

impl<'a> Fold<'a> for ub::PoisonOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone().unwrap_or_else(poison))])
    }
}

impl<'a> Materialize<'a> for ub::PoisonOp {
    /// 只物化 poison；`#ub.poison` 是缺省值，不写出来
    fn materialize(ssa: &SsaCfg<'a>, value: &Attribute<'static>, ty: Ty) -> Option<Self> {
        let ty = ssa.interners().legacy_type(ty);
        if !value.is_poison() {
            return None;
        }
        Some(Self {
            value: (*value != poison()).then(|| value.clone()),
            result: ty.clone(),
            ..Default::default()
        })
    }
}
