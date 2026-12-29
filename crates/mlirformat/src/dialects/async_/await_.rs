use super::*;

use mlircontext::{Context, Interners, StaticSingleAssignment, Ty};

use crate::{Body, Cursor, IRParse, IRPrint, ParseError, Printer};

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

/// `!async.value<T>` 的 `T`
pub(super) fn unwrapped(itn: &Interners, t: Ty) -> Option<Ty> {
    let body = Body::of_ty(itn, t, "async.value").filter(|b| !b.is_empty())?.trim();
    let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
    Some(Cursor::fixed_type(itn, inner))
}

impl<'a> IRParse<'a> for AwaitOp {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let operand = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        let result = unwrapped(ssa.cfg().interners(), ty);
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
