use super::*;

use mlircontext::TypeData;

/// `func.call_indirect %callee(%args) {attrs} : (ins) -> outs`
#[mlir::op(
    "func.call_indirect",
    traits(AnyType(callee_operands, results), CalleeTypes(callee, callee_operands, results))
)]
pub struct CallIndirect {
    pub callee: ValueId,
    #[name = "calleeOperands"]
    pub callee_operands: Vec<ValueId>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for CallIndirect {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = p.value(ssa)?;
        p.expect("(")?;
        let callee_operands = p.values(ssa)?;
        p.expect(")")?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let f = p.fn_ty()?;
        let callee_ty = ssa.cfg().interners().ty(TypeData::Function { inputs: f.0.clone().into(), results: f.1.clone().into() });
        p.typed(ssa, callee, callee_ty);
        for (v, t) in callee_operands.iter().zip(&f.0) {
            p.typed(ssa, *v, *t);
        }
        let results = f.1;
        Ok(CallIndirect { callee, callee_operands, results, attrs })
    }
}

impl IRPrint for CallIndirect {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ins: Vec<Ty> = self.callee_operands.iter().map(|v| ssa.value(*v).ty()).collect();
        format!(" {}({}){} : {}", p.value(self.callee), p.values(&self.callee_operands), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]), crate::Printer::signature_text(ssa.cfg().interners(), &ins, &self.results))
    }
}
