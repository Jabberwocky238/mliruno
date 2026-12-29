use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.comdat",
    format = "$sym_name $body attr-dict",
    traits(NoRegionArguments, NoTerminator, SymbolTable, StrAttr(sym_name))
)]
pub struct ComdatOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    pub body: RegionId,
}

/// 符号：COMDAT 表本身：`public`、`external`
impl crate::Symbol for ComdatOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        crate::Const::str_of(ctx, self.sym_name).unwrap_or("")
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
