use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target (`index` `=` $index^)? `sg_layout` `=` custom<DynamicIndexList>($sg_layout, $static_sg_layout) `sg_data` `=` custom<DynamicIndexList>($sg_data, $static_sg_data) (`inst_data` `=` custom<DynamicIndexList>($inst_data, $static_inst_data)^)? (`order` `=` $order^)? (`slice_dims` `=` $slice_dims^)? attr-dict `:` qualified(type(operands))`
#[mlir::op(
    "transform.xegpu.set_anchor_layout",
    traits(AttrSizedOperandSegments)
)]
pub struct SetAnchorLayoutOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub index: Option<Attribute<'static>>,
    #[slot(sg_layout_ty)]
    pub sg_layout: Vec<ValueId>,
    #[slot(sg_data_ty)]
    pub sg_data: Vec<ValueId>,
    #[slot(inst_data_ty)]
    pub inst_data: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_sg_layout: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_sg_data: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_inst_data: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub order: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub slice_dims: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub sg_layout_ty: Vec<Type<'static>>,
    pub sg_data_ty: Vec<Type<'static>>,
    pub inst_data_ty: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for SetAnchorLayoutOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.xegpu.set_anchor_layout", true);
        let target = p.value(ssa)?;
        if p.eat_kw("index") {
            p.expect("=")?;
            let n = syntax::signed(p)?;
            f.attr("index", syntax::int(64, n));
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
        f.finish(p)
    }
}

impl IRPrint for SetAnchorLayoutOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let mut out = format!(" {}", p.value(self.target));
        if let Some(n) = self.index.as_ref().and_then(syntax::int_of) {
            out.push_str(&format!(" index = {n}"));
        }
        out.push_str(&format!(" sg_layout = {}", syntax::show_list(p, &self.sg_layout, self.static_sg_layout.as_ref())));
        out.push_str(&format!(" sg_data = {}", syntax::show_list(p, &self.sg_data, self.static_sg_data.as_ref())));
        if self.static_inst_data.is_some() {
            out.push_str(&format!(" inst_data = {}", syntax::show_list(p, &self.inst_data, self.static_inst_data.as_ref())));
        }
        out.push_str(&syntax::show_opt_ints("order", &self.order));
        out.push_str(&syntax::show_opt_ints("slice_dims", &self.slice_dims));
        out.push_str(&syntax::dict(p, &s, &["index", "static_sg_layout", "static_sg_data", "static_inst_data", "order", "slice_dims"], &[], false));
        out.push_str(&syntax::show_operand_types(ssa, &s));
        out
    }
}
