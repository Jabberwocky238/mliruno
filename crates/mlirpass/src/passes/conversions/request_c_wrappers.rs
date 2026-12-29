//! `RequestCWrappers`：给每个 `func.func` 加上 `llvm.emit_c_interface`（对应 MLIR 的 `-llvm-request-c-wrappers`），
//! 之后 `convert-func-to-llvm` 会为它们生成 `_mlir_ciface_<名字>` 包装函数。已有这个属性的不重复加。

use functable::MultiThreadExecutor;
use mlircontext::{Attr, Sym, OpId};
use mlirformat::dialects::func;
use StaticSingleAssignment;

use super::Split;
use crate::{Pass, PassCx, PassError};

/// 要求 C 接口包装的属性名（同 MLIR `LLVMDialect::getEmitCWrapperAttrName`）
const EMIT_C_INTERFACE: &str = "llvm.emit_c_interface";

/// func.func 一律要求 C 接口包装
#[derive(Debug, Default, Clone, Copy)]
pub struct RequestCWrappers;

impl RequestCWrappers {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for RequestCWrappers {
    fn name(&self) -> &str {
        "llvm-request-c-wrappers"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let funcs: alloc::vec::Vec<OpId> = core::iter::once(op).chain(Split::ops_within(ssa, op, &[])).filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            if !ssa.op(f).data().has_attr(ssa.cfg().interners(), EMIT_C_INTERFACE) {
                ssa.op_mut(f).edit_attrs(|o, itn| o.push_attr(itn, NamedAttr { name: Str::from(EMIT_C_INTERFACE), value: None }));
            }
        }
        Ok(())
    }
}
