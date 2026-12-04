use super::*;

#[mlir::op("arith.select", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct Select<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(result, name = "falseValue")]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for Select<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}, {}, {}", ids.v(self.condition), ids.v(self.true_value), ids.v(self.false_value))?;
        p.attr_dict("", &self.attrs, &[])?;
        match self.condition_ty {
            Type::I1 => write!(p, " : {}", self.result)?,
            ref c => write!(p, " : {c}, {}", self.result)?,
        }
        p.loc(&self.loc)
    }
}

impl Parse for Select<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        p.expect(",")?;
        let true_value = p.value()?;
        p.expect(",")?;
        let false_value = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let first = p.ty()?;
        let (condition_ty, result) = if p.eat(",") { (first, p.ty()?) } else { (Type::I1, first) };
        let op = Select { condition, true_value, false_value, condition_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
