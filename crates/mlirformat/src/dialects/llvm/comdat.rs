use super::*;

use crate::SymbolName;

#[mlir::op(
    "llvm.comdat",
    format = "$sym_name $body attr-dict",
    traits(NoRegionArguments, NoTerminator, SymbolTable, StrAttr(sym_name))
)]
pub struct ComdatOp {
    pub sym_name: SymbolName,
    pub body: RegionId,
}

/// 符号：COMDAT 表本身：`public`、`external`
impl crate::Symbol for ComdatOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        crate::Const::str_of(ctx, self.sym_name.0).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Context) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Context) -> crate::Linkage {
        crate::Linkage::External
    }
}
