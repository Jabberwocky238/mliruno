use alloc::format;

use mlirformat::index::{BoolConstantOp, ConstantOp};
use mlirformat::Attribute;

use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::Implementations;
use crate::BodyCx;
use crate::{asm_result_names_only, Body, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct IndexDialect;

impl Dialect for IndexDialect {
    fn namespace(&self) -> &str {
        "index"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, ConstantOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, BoolConstantOp: OpAsmOpInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for ConstantOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], &format!("idx{}", self.value));
    }

    asm_result_names_only!();
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for BoolConstantOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], if matches!(self.value, Attribute::Bool(true)) { "true" } else { "false" });
    }

    asm_result_names_only!();
}
