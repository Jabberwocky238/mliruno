use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target `input_sg_layout` `=` custom<DynamicIndexList>($input_sg_layout, $static_input_sg_layout) `input_sg_data` `=` custom<DynamicIndexList>($input_sg_data, $static_input_sg_data) (`input_inst_data` `=` custom<DynamicIndexList>($input_inst_data, $static_input_inst_data)^)? (`input_order` `=` $input_order^)? `target_sg_layout` `=` custom<DynamicIndexList>($target_sg_layout, $static_target_sg_layout) `target_sg_data` `=` custom<DynamicIndexList>($target_sg_data, $static_target_sg_data) (`target_inst_data` `=` custom<DynamicIndexList>($target_inst_data, $static_target_inst_data)^)? (`target_order` `=` $target_order^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.xegpu.convert_layout",
    results(new_convert_op),
    traits(AttrSizedOperandSegments)
)]
pub struct ConvertLayoutOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(input_sg_layout_ty)]
    pub input_sg_layout: Vec<ValueId>,
    #[slot(input_sg_data_ty)]
    pub input_sg_data: Vec<ValueId>,
    #[slot(input_inst_data_ty)]
    pub input_inst_data: Vec<ValueId>,
    #[slot(target_sg_layout_ty)]
    pub target_sg_layout: Vec<ValueId>,
    #[slot(target_sg_data_ty)]
    pub target_sg_data: Vec<ValueId>,
    #[slot(target_inst_data_ty)]
    pub target_inst_data: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub input_order: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_input_sg_layout: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_input_sg_data: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_input_inst_data: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_target_sg_layout: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_target_sg_data: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_target_inst_data: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub target_order: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub input_sg_layout_ty: Vec<Type<'static>>,
    pub input_sg_data_ty: Vec<Type<'static>>,
    pub input_inst_data_ty: Vec<Type<'static>>,
    pub target_sg_layout_ty: Vec<Type<'static>>,
    pub target_sg_data_ty: Vec<Type<'static>>,
    pub target_inst_data_ty: Vec<Type<'static>>,
    #[dtype(name = "newConvertOp")]
    pub new_convert_op: Type<'static>,
}

impl<'a> IRParse<'a> for ConvertLayoutOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.xegpu.convert_layout", true);
        let target = p.value(ssa)?;
        let mut groups: [Vec<ValueId>; 6] = Default::default();
        let mut k = 0;
        for side in ["input", "target"] {
            for (part, required) in [("sg_layout", true), ("sg_data", true), ("inst_data", false)] {
                let kw = format!("{side}_{part}");
                if p.eat_kw(&kw) {
                    p.expect("=")?;
                    let attr = match k {
                        0 => "static_input_sg_layout",
                        1 => "static_input_sg_data",
                        2 => "static_input_inst_data",
                        3 => "static_target_sg_layout",
                        4 => "static_target_sg_data",
                        _ => "static_target_inst_data",
                    };
                    groups[k] = f.index_list(p, ssa, attr)?;
                } else if required {
                    return p.err(format!("expected `{kw}`"));
                }
                k += 1;
            }
            f.opt_ints(p, if side == "input" { "input_order" } else { "target_order" }, 32)?;
        }
        f.operand(target);
        for g in &groups {
            f.operands(g);
        }
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(p)
    }
}

impl IRPrint for ConvertLayoutOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let mut out = format!(" {}", p.value(self.target));
        let parts = [
            ("input_sg_layout", &self.input_sg_layout, &self.static_input_sg_layout),
            ("input_sg_data", &self.input_sg_data, &self.static_input_sg_data),
            ("input_inst_data", &self.input_inst_data, &self.static_input_inst_data),
            ("target_sg_layout", &self.target_sg_layout, &self.static_target_sg_layout),
            ("target_sg_data", &self.target_sg_data, &self.static_target_sg_data),
            ("target_inst_data", &self.target_inst_data, &self.static_target_inst_data),
        ];
        for (k, (kw, vs, a)) in parts.iter().enumerate() {
            if a.is_some() || k % 3 != 2 {
                out.push_str(&format!(" {kw} = {}", syntax::show_list(p, vs, a.as_ref())));
            }
            if k == 2 {
                out.push_str(&syntax::show_opt_ints("input_order", &self.input_order));
            }
        }
        out.push_str(&syntax::show_opt_ints("target_order", &self.target_order));
        let elided = ["static_input_sg_layout", "static_input_sg_data", "static_input_inst_data", "static_target_sg_layout", "static_target_sg_data", "static_target_inst_data", "input_order", "target_order"];
        out.push_str(&syntax::dict(p, &s, &elided, &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}
