use super::*;

use mlircontext::{Context, StaticSingleAssignment};
use crate::{Cursor, IRParse, IRPrint, ParseError, Printer};
use crate::traits::AsyncTy;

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
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let storage = p.value(ssa)?;
        p.ws();
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty_stripped("!async.value")?;
        let itn = ssa.cfg().interners();
        let Some(result) = AsyncTy::unwrapped(itn, ty) else { return p.err("expected !async.value type") };
        p.typed(ssa, storage, ty);
        Ok(RuntimeLoadOp { storage, result, attrs })
    }
}

impl IRPrint for RuntimeLoadOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        alloc::format!(" {}{} : {}", p.value(self.storage), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]), Printer::type_stripped(ssa.cfg().interners(), ssa.value(self.storage).ty(), "!async.value"))
    }
}
