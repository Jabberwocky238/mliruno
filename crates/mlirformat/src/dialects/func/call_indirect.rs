use super::*;

/// `func.call_indirect %callee(%args) {attrs} : (ins) -> outs`
#[mlir::op("func.call_indirect", results(results))]
pub struct CallIndirect {
    #[slot(callee_ty)]
    pub callee: ValueId,
    #[slot(arg_types, name = "calleeOperands")]
    pub callee_operands: Vec<ValueId>,
    pub callee_ty: Type<'static>,
    pub arg_types: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for CallIndirect {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = p.value(ssa)?;
        p.expect("(")?;
        let callee_operands = p.values(ssa)?;
        p.expect(")")?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let f = p.fn_ty()?;
        let callee_ty = Type::Function(Box::new(f.clone())).into_static();
        p.typed(ssa, callee, callee_ty.clone());
        for (v, t) in callee_operands.iter().zip(&f.inputs) {
            p.typed(ssa, *v, t.clone());
        }
        let arg_types = f.inputs.into_iter().map(IntoStatic::into_static).collect();
        let results = f.results.into_iter().map(IntoStatic::into_static).collect();
        Ok(CallIndirect { callee, callee_operands, callee_ty, arg_types, results, attrs })
    }
}

impl IRPrint for CallIndirect {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ins: Vec<Type<'_>> = self.callee_operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
        format!(" {}({}){} : {}", p.value(self.callee), p.values(&self.callee_operands), p.attr_dict(&self.attrs, &[]), Signature(&ins, &self.results))
    }
}
