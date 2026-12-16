use super::*;

use mlircontext::{NamedAttr, Shaped, ShapedKind, Str};

/// `vector.outerproduct %lhs, %rhs[, %acc {attrs}] : vector<..>, vector<..> | t`
///
/// 照 MLIR：读入时 `kind` 缺省补 `add`；只有带 `%acc` 时才写属性（`kind` 也在其中）。
/// 结果是 `lhs` 首维 × `rhs` 首维（`rhs` 是标量时只有一维）。
#[mlir::op(
    "vector.outerproduct",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, OuterProduct(lhs, rhs, acc, kind, result))
)]
pub struct OuterProductOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attribute<'static>>,
    pub result: Ty,
}

/// 结果类型：`[lhs 首维, rhs 首维]`（`rhs` 不是向量时只有 `lhs` 首维），元素同 `lhs`
fn result_type(lhs: &Type<'_>, rhs: &Type<'_>) -> Option<Type<'static>> {
    let l = lhs.shaped()?;
    let mut shape = vec![l.shape.as_ref()?.first()?.clone()];
    if let Some(r) = rhs.shaped().filter(|s| s.kind == ShapedKind::Vector) {
        shape.push(r.shape.as_ref()?.first()?.clone());
    }
    Some(Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: Box::new((*l.elem).clone().into_static()), extras: Vec::new() })))
}

impl<'a> IRParse<'a> for OuterProductOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = OuterProductOp { lhs: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.rhs = p.value(ssa)?;
        if p.eat(",") {
            op.acc.push(p.value(ssa)?);
        }
        for a in p.opt_dict()? {
            match (&*a.name, a.value) {
                ("kind", v) => op.kind = v.map(IntoStatic::into_static),
                (_, value) => op.attrs.push(NamedAttr { name: Str::from(String::from(&*a.name)), value: value.map(IntoStatic::into_static) }),
            }
        }
        if op.kind.is_none() {
            op.kind = Some(Attribute::dialect_with("vector.kind", "add"));
        }
        p.expect(":")?;
        let lhs_ty = p.ty()?.into_static();
        p.expect(",")?;
        let rhs_ty = p.ty()?.into_static();
        let Some(t) = result_type(&lhs_ty, &rhs_ty) else { return p.err("expected vector type for operand #1") };
        op.result = ssa.interners().legacy_ty(&t);
        p.typed(ssa, op.lhs, lhs_ty.clone());
        p.typed(ssa, op.rhs, rhs_ty.clone());
        for v in &op.acc {
            p.typed(ssa, *v, t.clone());
        }
        Ok(op)
    }
}

impl IRPrint for OuterProductOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}, {}", p.value(self.lhs), p.value(self.rhs));
        if let Some(&acc) = self.acc.first() {
            out.push_str(&format!(", {}", p.value(acc)));
            let mut attrs = self.attrs.clone();
            if let Some(k) = &self.kind {
                attrs.push(mlircontext::NamedAttr::of("kind", k.clone()));
                attrs.sort_by(|a, b| a.name.cmp(&b.name));
            }
            out.push_str(&p.attr_dict(&attrs, &[]));
        }
        out.push_str(&format!(" : {}, {}", ssa.value(self.lhs).ty(), ssa.value(self.rhs).ty()));
        out
    }
}
