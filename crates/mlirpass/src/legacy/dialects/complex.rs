use mlirformat::complex::ConstantOp;

use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::Implementations;
use crate::BodyCx;
use crate::{asm_result_names_only, Body, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct ComplexDialect;

impl Dialect for ComplexDialect {
    fn namespace(&self) -> &str {
        "complex"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ComplexCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, ConstantOp: OpAsmOpInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for ConstantOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], "cst");
    }

    asm_result_names_only!();
}
