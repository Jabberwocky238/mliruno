//! tosa 方言的折叠与常量物化（MLIR `Dialect/Tosa/IR/TosaCanonicalizations.cpp`、`TosaOps.cpp`）。
//!
//! - `tosa.const` / `tosa.const_shape` 的值是它的属性；
//! - `tosa.argmax` 沿长度为 1 的轴：全 0；
//! - `tosa.transpose`：splat 常量换成结果形状的 splat；恒等置换且类型相同取输入；
//! - 物化：`!tosa.shape` 类型的整数元素常量用 `tosa.const_shape`，其余元素常量用 `tosa.const`（`TosaDialect::materializeConstant`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, IntoStatic, OpId, Scalar, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::{self, tosa};

use super::{Fold, FoldTable, Folded, Materialize};

impl FoldTable {
    /// tosa 方言的折叠与常量物化
    pub(super) fn tosa(&mut self) -> &mut Self {
        self.add::<dialects::tosa::ConstOp>().add::<dialects::tosa::ConstShapeOp>().add::<dialects::tosa::ArgmaxOp>().add::<dialects::tosa::TransposeOp>();
        self.materialize_with::<dialects::tosa::ConstShapeOp>("tosa");
        self.materialize_with::<dialects::tosa::ConstOp>("tosa");
        self
    }
}

/// `!tosa.shape<N>` 类型
fn is_shape_type(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Extended(e) if &*e.name == "tosa.shape")
}

/// 静态形状的张量类型的各维
fn static_dims(ty: &Type<'_>) -> Option<Vec<i64>> {
    let d = ty.dims()?;
    (!d.contains(&mlircontext::Dim::DYNAMIC)).then_some(d)
}

impl<'a> Fold<'a> for tosa::ConstOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.values.clone())])
    }
}

impl<'a> Fold<'a> for tosa::ConstShapeOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.values.clone())])
    }
}

impl<'a> Fold<'a> for tosa::ArgmaxOp {
    /// 输入、输出都是静态形状，沿 `axis` 长度为 1：全 0
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let input = ssa.value(ssa.op(op).operands()[0]).ty().clone();
        let (shape, _) = (static_dims(&input)?, static_dims(&self.output)?);
        let axis = usize::try_from(self.axis.int().ok()?).ok()?;
        if *shape.get(axis)? != 1 {
            return None;
        }
        let elem = self.output.element_type().clone();
        let width = elem.bit_width()?;
        Some(vec![Folded::Attr(Attribute::from(Const::splat(Scalar::Int(ApInt::new(width, 0)), self.output.clone())))])
    }
}

impl<'a> Fold<'a> for tosa::TransposeOp {
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let input = ssa.op(op).operands()[0];
        if let Some(k) = c.first().copied().flatten().and_then(Const::elements_attr)
            && k.is_splat()
            && static_dims(&self.output).is_some()
            && k.ty.element_type() == self.output.element_type()
        {
            return Some(vec![Folded::Attr(Attribute::from(Const::splat(k.at(0), self.output.clone())).into_static())]);
        }
        let perms = self.perms.dense_values()?;
        if !perms.iter().enumerate().all(|(i, &p)| p == i as i64) {
            return None;
        }
        (*ssa.value(input).ty() == self.output).then(|| vec![Folded::Value(input)])
    }
}

/// 元素常量（`dense<..>` 等）
fn is_elements(value: &Attribute<'_>) -> bool {
    Const::elements_attr(value).is_some() || matches!(value, Attribute::Builtin { name, .. } if &**name == "dense_resource")
}

impl<'a> Materialize<'a> for tosa::ConstShapeOp {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        if !is_shape_type(ty) || !is_elements(value) {
            return None;
        }
        Some(Self { values: value.clone(), output: ty.clone().into_static(), ..Default::default() })
    }
}

impl<'a> Materialize<'a> for tosa::ConstOp {
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        if is_shape_type(ty) || !is_elements(value) {
            return None;
        }
        Some(Self { values: value.clone(), output: ty.clone().into_static(), ..Default::default() })
    }
}
