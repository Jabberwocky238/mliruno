use super::*;

use mlircontext::{Attr, Interners, ShapedKind, TypeData};

/// `vector.outerproduct %lhs, %rhs[, %acc {attrs}] : vector<..>, vector<..> | t`
///
/// 照 MLIR：读入时 `kind` 缺省补 `add`；只有带 `%acc` 时才写属性（`kind` 也在其中）。
/// 结果是 `lhs` 首维 × `rhs` 首维（`rhs` 是标量时只有一维）。
#[mlir::op(
    "vector.outerproduct",
    traits(Pure, OuterProduct(lhs, rhs, acc, kind, result))
)]
pub struct OuterProductOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attr>,
    pub result: Ty,
}

/// 结果类型：`[lhs 首维, rhs 首维]`（`rhs` 不是向量时只有 `lhs` 首维），元素同 `lhs`
fn result_type(itn: &Interners, lhs: Ty, rhs: Ty) -> Option<Ty> {
    let l = crate::Shaped::vector(lhs, itn)?;
    let mut shape = vec![*l.shape?.first()?];
    if let Some(r) = crate::Shaped::vector(rhs, itn) {
        shape.push(*r.shape?.first()?);
    }
    Some(itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(shape.into()), elem: l.elem, extras: Default::default() }))
}

impl<'a> IRParse<'a> for OuterProductOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = OuterProductOp { lhs: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.rhs = p.value(ssa)?;
        if p.eat(",") {
            op.acc.push(p.value(ssa)?);
        }
        for (name, value) in p.opt_dict()? {
            match ssa.cfg().interners().sym_str(name) {
                // 只写名字的算没给值
                "kind" => op.kind = Some(value).filter(|v| *v != Attr::UNIT),
                _ => op.attrs.push((name, value)),
            }
        }
        op.kind = op.kind.or_else(|| Some(Body::attr(ssa.cfg().interners(), "vector.kind", "<add>")));
        p.expect(":")?;
        let lhs_ty = p.ty()?;
        p.expect(",")?;
        let rhs_ty = p.ty()?;
        let Some(t) = result_type(ssa.cfg().interners(), lhs_ty, rhs_ty) else { return p.err("expected vector type for operand #1") };
        op.result = t;
        p.typed(ssa, op.lhs, lhs_ty);
        p.typed(ssa, op.rhs, rhs_ty);
        for v in &op.acc {
            p.typed(ssa, *v, t);
        }
        Ok(op)
    }
}

impl IRPrint for OuterProductOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = format!(" {}, {}", p.value(self.lhs), p.value(self.rhs));
        if let Some(&acc) = self.acc.first() {
            out.push_str(&format!(", {}", p.value(acc)));
            let mut attrs = self.attrs.clone();
            if let Some(k) = self.kind {
                attrs.push((itn.sym("kind"), k));
                attrs.sort_by_key(|a| itn.sym_str(a.0));
            }
            out.push_str(&p.attr_dict(itn, &attrs, &[]));
        }
        out.push_str(&format!(" : {}", Printer::types_text(itn, [ssa.value(self.lhs).ty(), ssa.value(self.rhs).ty()])));
        out
    }
}
