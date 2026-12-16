use super::*;

use mlircontext::{Context, IntoStatic};

use super::await_::unwrapped;
use crate::{Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

/// `async.runtime.load %v [{attrs}] : <T>`：从 `!async.value<T>` 读出 `T`（结果类型由操作数类型解开，同上游
/// `InferTypeOpInterface`；操作数类型按 `!async.value` 去掉前缀写）
#[mlir::op(
    "async.runtime.load",
    traits(AnyTypeOf<Async_ValueType>(storage), AnyType(result), TypesMatchWith<ValueOfStorage>(storage, result))
)]
pub struct RuntimeLoadOp {
    pub storage: ValueId,
    pub result: Ty,
}

impl<'a> IRParse<'a> for RuntimeLoadOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let storage = p.value(ssa)?;
        p.ws();
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let ty = p.ty_stripped("!async.value")?;
        let Some(result) = unwrapped(&ty) else { return p.err("expected !async.value type") };
        p.typed(ssa, storage, ty);
        let result = ssa.interners().legacy_ty(&result);
        Ok(RuntimeLoadOp { storage, result, attrs })
    }
}

impl IRPrint for RuntimeLoadOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        alloc::format!(" {}{} : {}", p.value(self.storage), p.attr_dict(&self.attrs, &[]), Printer::type_stripped(ssa.value(self.storage).ty(), "!async.value"))
    }
}
