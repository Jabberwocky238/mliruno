//! complex 方言的常量（MLIR `ComplexOps.cpp`）：`complex.constant` 的值是 `[实部, 虚部]` 两个元素的数组。

use mlircontext::{Attribute, IntoStatic, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::complex;

use alloc::vec;
use alloc::vec::Vec;

use super::{Fold, FoldTable, Folded, Materialize};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<complex::ConstantOp>();
    t.materialize_with::<complex::ConstantOp>("complex");
}

impl<'a> Fold<'a> for complex::ConstantOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for complex::ConstantOp {
    /// `isBuildableWith`：类型是 complex，值是两个元素的数组，元素类型都是 complex 的元素类型
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        let Type::Complex(elem) = ty else { return None };
        let Attribute::Array(parts) = value else { return None };
        let elem = (**elem).clone().into_static();
        (parts.len() == 2 && parts.iter().all(|p| p.own_type().as_ref() == Some(&elem))).then(|| Self {
            value: value.clone(),
            complex: ty.clone().into_static(),
            ..Default::default()
        })
    }
}
