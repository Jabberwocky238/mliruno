use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// `%target after (%chunk | 42) {attrs} : t[, u]`（MLIR 的 `SplitOp::parse` / `print`）
#[mlir::op(
    "transform.structured.split",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(split_list), Split(dynamic_chunk_sizes, static_chunk_sizes), I64Attr(dimension), I64Attr(static_chunk_sizes))
)]
pub struct SplitOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attr,
    pub dynamic_chunk_sizes: Option<ValueId>,
    #[attr(int = "i64")]
    pub static_chunk_sizes: Attr,
    pub multiway: bool,
    pub split_list: Ty,
}

impl<'a> IRParse<'a> for SplitOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.split", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("after") {
            return p.err("expected `after`");
        }
        let dynamic = if p.at(b'%') { Some(p.value(ssa)?) } else { None };
        if dynamic.is_none() {
            let n = syntax::signed(p)?;
            f.attr("static_chunk_sizes", Body::int_attr(p.interners(), n, Ty::I64));
        } else {
            f.attr("static_chunk_sizes", Body::int_attr(p.interners(), i64::MIN, Ty::I64));
        }
        f.read_dict(p)?;
        p.expect(":")?;
        let tt = p.ty()?;
        p.typed(ssa, target, tt);
        if let Some(d) = dynamic {
            p.expect(",")?;
            let dt = p.ty()?;
            p.typed(ssa, d, dt);
        }
        f.operand(target);
        f.opt_operand(dynamic);
        f.results([tt]);
        f.finish(ssa, p)
    }
}

impl IRPrint for SplitOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let chunk = match (self.dynamic_chunk_sizes, itn.attr_data(self.static_chunk_sizes).as_i64()) {
            (Some(v), _) => p.value(v),
            (None, n) => format!("{}", n.unwrap_or(0)),
        };
        let mut out = format!(" {} after {chunk} {}", p.value(self.target), syntax::dict::<Self>(p, itn, &s, &["static_chunk_sizes"], &[], false));
        out.push_str(&format!(" : {}", Printer::type_text(itn, ssa.value(self.target).ty())));
        if let Some(v) = self.dynamic_chunk_sizes {
            out.push_str(&format!(", {}", Printer::type_text(itn, ssa.value(v).ty())));
        }
        out
    }
}
