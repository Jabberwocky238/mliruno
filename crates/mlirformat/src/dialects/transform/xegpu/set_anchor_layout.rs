use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target (`index` `=` $index^)? `sg_layout` `=` custom<DynamicIndexList>($sg_layout, $static_sg_layout) `sg_data` `=` custom<DynamicIndexList>($sg_data, $static_sg_data) (`inst_data` `=` custom<DynamicIndexList>($inst_data, $static_inst_data)^)? (`order` `=` $order^)? (`slice_dims` `=` $slice_dims^)? attr-dict `:` qualified(type(operands))`
#[mlir::op(
    "transform.xegpu.set_anchor_layout",
    traits(TransformOpInterface, I64Attr(index), DenseI64ArrayAttr(static_sg_layout), DenseI64ArrayAttr(static_sg_data), DenseI64ArrayAttr(static_inst_data), DenseI32ArrayAttr(order), DenseI64ArrayAttr(slice_dims))
)]
pub struct SetAnchorLayoutOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub index: Option<Attr>,
    pub sg_layout: Vec<ValueId>,
    pub sg_data: Vec<ValueId>,
    pub inst_data: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_sg_layout: Option<Attr>,
    #[attr(dense = "i64")]
    pub static_sg_data: Option<Attr>,
    #[attr(dense = "i64")]
    pub static_inst_data: Option<Attr>,
    #[attr(dense = "i32")]
    pub order: Option<Attr>,
    #[attr(dense = "i64")]
    pub slice_dims: Option<Attr>,
}

impl<'a> IRParse<'a> for SetAnchorLayoutOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.xegpu.set_anchor_layout", true);
        let target = p.value(ssa)?;
        if p.eat_kw("index") {
            p.expect("=")?;
            let n = syntax::signed(p)?;
            f.attr("index", Body::int_attr(p.interners(), n, Ty::I64));
        }
        if !p.eat_kw("sg_layout") {
            return p.err("expected `sg_layout`");
        }
        p.expect("=")?;
        let layout = f.index_list(p, ssa, "static_sg_layout")?;
        if !p.eat_kw("sg_data") {
            return p.err("expected `sg_data`");
        }
        p.expect("=")?;
        let data = f.index_list(p, ssa, "static_sg_data")?;
        let mut inst = Vec::new();
        if p.eat_kw("inst_data") {
            p.expect("=")?;
            inst = f.index_list(p, ssa, "static_inst_data")?;
        }
        f.opt_ints(p, "order", 32)?;
        f.opt_ints(p, "slice_dims", 64)?;
        f.operand(target);
        f.operands(&layout);
        f.operands(&data);
        f.operands(&inst);
        f.read_dict(p)?;
        f.read_operand_types(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for SetAnchorLayoutOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!(" {}", p.value(self.target));
        if let Some(n) = self.index.and_then(|a| itn.attr_data(a).as_i64()) {
            out.push_str(&format!(" index = {n}"));
        }
        out.push_str(&format!(" sg_layout = {}", syntax::show_list(p, itn, &self.sg_layout, self.static_sg_layout)));
        out.push_str(&format!(" sg_data = {}", syntax::show_list(p, itn, &self.sg_data, self.static_sg_data)));
        if self.static_inst_data.is_some() {
            out.push_str(&format!(" inst_data = {}", syntax::show_list(p, itn, &self.inst_data, self.static_inst_data)));
        }
        out.push_str(&syntax::show_opt_ints(itn, "order", self.order));
        out.push_str(&syntax::show_opt_ints(itn, "slice_dims", self.slice_dims));
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["index", "static_sg_layout", "static_sg_data", "static_inst_data", "order", "slice_dims"], &[], false));
        out.push_str(&syntax::show_operand_types(ssa, &s));
        out
    }
}
