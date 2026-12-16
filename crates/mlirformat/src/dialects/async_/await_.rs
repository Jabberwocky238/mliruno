use super::*;

use mlircontext::{Context, IntoStatic};

use crate::{Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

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
pub(super) fn unwrapped(t: &Type<'_>) -> Option<Type<'static>> {
    let Type::Extended(e) = t else { return None };
    if &*e.name != "async.value" {
        return None;
    }
    if let Some(Attribute::Type(t)) = e.params.first() {
        return Some(t.clone().into_static());
    }
    let body = e.body.as_deref()?.trim();
    let inner = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
    Some(Cursor::fixed_type(inner))
}

impl<'a> IRParse<'a> for AwaitOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let operand = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        let result = unwrapped(&ty).map(|t| ssa.interners().legacy_ty(&t));
        p.typed(ssa, operand, ty);
        p.ws();
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(AwaitOp { operand, result, attrs })
    }
}

impl IRPrint for AwaitOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        alloc::format!(" {} : {}{}", p.value(self.operand), ssa.value(self.operand).ty(), p.attr_dict(&self.attrs, &[]))
    }
}
