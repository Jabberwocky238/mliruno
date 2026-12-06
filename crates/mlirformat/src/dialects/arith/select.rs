use super::*;

#[mlir::op(
    "arith.select",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct Select {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(result, name = "falseValue")]
    pub false_value: ValueId,
    pub condition_ty: Type<'static>,
    pub result: Type<'static>,
}

/// custom 形式：`%c, %t, %f {attrs} : t`（条件为 `i1`）或 `: ct, t`
impl<'a> IRParse<'a> for Select {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let condition = p.value(ssa)?;
        p.expect(",")?;
        let true_value = p.value(ssa)?;
        p.expect(",")?;
        let false_value = p.value(ssa)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let first = p.ty()?.into_static();
        let (condition_ty, result) = if p.eat(",") { (first, p.ty()?.into_static()) } else { (Type::int(1), first) };
        p.typed(ssa, condition, condition_ty.clone());
        p.typed(ssa, true_value, result.clone());
        p.typed(ssa, false_value, result.clone());
        Ok(Select { condition, true_value, false_value, condition_ty, result, attrs })
    }
}

impl IRPrint for Select {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}, {}, {}", p.value(self.condition), p.value(self.true_value), p.value(self.false_value));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        match ssa.value_type(self.condition) {
            c if *c == Type::int(1) => out.push_str(&format!(" : {}", self.result)),
            c => out.push_str(&format!(" : {c}, {}", self.result)),
        }
        out
    }
}
