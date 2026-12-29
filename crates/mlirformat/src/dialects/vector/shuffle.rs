use super::*;

use mlircontext::{Attr, Dim, Context, ShapedKind, TypeData};

/// `vector.shuffle %v1, %v2 [i, ..] {attrs} : vector<..>, vector<..>`
///
/// 结果类型照 MLIR 的 `ShuffleOp::inferReturnTypes`：首维是 mask 的长度（至少 1），其余维同 `%v1`。
#[mlir::op(
    "vector.shuffle",
    traits(Pure, ShuffleMask(v1, v2, mask, vector))
)]
pub struct Shuffle {
    pub v1: ValueId,
    pub v2: ValueId,
    #[attr(dense = "i64")]
    pub mask: Attr,
    pub vector: Ty,
}

/// 结果类型：首维为 mask 长度（至少 1），后接 `v1` 除首维外的各维（0 维时没有）
fn result_type(ctx: &Context, v1: Ty, n: usize) -> Option<Ty> {
    let s = crate::Shaped::of(v1, ctx)?;
    let shape = core::iter::once(Dim::Static(n.max(1) as i64)).chain(s.shape.unwrap_or(&[]).iter().skip(1).cloned()).collect();
    Some(ctx.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: s.elem, extras: Default::default() }))
}

impl<'a> IRParse<'a> for Shuffle {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = Shuffle { v1: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.v2 = p.value(ssa)?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
        })?;
        let n = values.len();
        op.mask = ssa.ctx().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() });
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let v1_ty = p.ty()?;
        p.expect(",")?;
        let v2_ty = p.ty()?;
        let Some(t) = result_type(ssa.ctx(), v1_ty, n) else { return p.err("expected vector type") };
        op.vector = t;
        p.typed(ssa, op.v1, v1_ty);
        p.typed(ssa, op.v2, v2_ty);
        Ok(op)
    }
}

impl IRPrint for Shuffle {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ctx = ssa.ctx();
        let mask: Vec<String> = match ctx.attr_data(self.mask) {
            AttrData::DenseArray { values, .. } => values.iter().map(|v| format!("{v}")).collect(),
            _ => Vec::new(),
        };
        let mut out = format!(" {}, {} [{}]", p.value(self.v1), p.value(self.v2), mask.join(", "));
        out.push_str(&p.attr_dict(ctx, &self.attrs, &[]));
        out.push_str(&format!(" : {}", Printer::types_text(ctx, [ssa.value(self.v1).ty(), ssa.value(self.v2).ty()])));
        out
    }
}
