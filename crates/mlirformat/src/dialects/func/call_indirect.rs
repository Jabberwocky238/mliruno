use super::*;

#[mlir::op("func.call_indirect", custom, results(results))]
pub struct CallIndirect<'a> {
    #[slot(callee_ty)]
    pub callee: ValueId,
    #[slot(arg_types, name = "calleeOperands")]
    pub callee_operands: Vec<ValueId>,
    pub callee_ty: Type<'a>,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl Print for CallIndirect<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.callee)?;
        p.write_char('(')?;
        p.values(&self.callee_operands, ", ")?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.callee_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for CallIndirect<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let callee = p.value()?;
        p.expect("(")?;
        let callee_operands = p.list(")", Parser::value)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        let (arg_types, results) = (ty.inputs.clone(), ty.results.clone());
        let op = CallIndirect { callee, callee_operands, callee_ty: Type::Function(alloc::boxed::Box::new(ty)), arg_types, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
