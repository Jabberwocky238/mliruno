use super::*;

use mlircontext::{Context, StaticSingleAssignment, Ty};

use crate::{Cursor, IRParse, IRPrint, ParseError, Printer};
use crate::traits::AsyncTy;

/// `async.await %x : !async.token` / `async.await %v : !async.value<T>`（结果为 `T`）[`{attrs}`]
/// （上游 `custom<AwaitResultType>`：只写操作数类型，结果类型由它解开）
#[mlir::op(
    "async.await",
    traits(Await(operand, result))
)]
pub struct AwaitOp {
    pub operand: ValueId,
    pub result: Option<Ty>,
}

impl<'a> IRParse<'a> for AwaitOp {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let operand = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        let result = AsyncTy::unwrapped(ssa.cfg().interners(), ty);
        p.typed(ssa, operand, ty);
        p.ws();
        let attrs = p.opt_dict()?;
        Ok(AwaitOp { operand, result, attrs })
    }
}

impl IRPrint for AwaitOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        alloc::format!(" {} : {}{}", p.value(self.operand), Printer::type_text(ssa.cfg().interners(), ssa.value(self.operand).ty()), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]))
    }
}
